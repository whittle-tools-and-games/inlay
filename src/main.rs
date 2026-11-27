use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::exit;

const CSS_PREFIX: &str = "<link rel=\"stylesheet\" href=\"";
const JS_PREFIX: &str = "<script src=\"";

fn main() {
  let args = std::env::args().skip(1);

  if args.len() == 0 {
    eprintln!("inlay needs at least one path to an HTML file.");
    exit(1);
  }

  for arg in args {
    let path = Path::new(&arg);
    if !path.is_file() {
      eprintln!("{} is not a file.", path.display());
      exit(1);
    }

    let reader = match File::open(path) {
      Ok(f) => BufReader::new(f),
      Err(e) => {
        eprintln!("Failed to open {}: {e}", path.display());
        exit(1);
      }
    };

    let mut deferred_js = String::new();

    for line in reader.lines() {
      let l = match line {
        Ok(l) => l,
        Err(e) => {
          eprintln!("Failed to read {}: {e}", path.display());
          exit(1);
        }
      };

      let tag = l.trim();
      if let Some(rest) = tag.strip_prefix(CSS_PREFIX)
        && let Some((href, _)) = rest.split_once('"')
      {
        let css_path = path.with_file_name(href);
        match fs::read_to_string(&css_path) {
          Ok(css) => println!("<style>\n{css}\n</style>"),
          Err(e) => {
            eprintln!("Failed to read {}: {e}", css_path.display());
            exit(1);
          }
        }
      } else if let Some(rest) = tag.strip_prefix(JS_PREFIX)
        && let Some((href, rhs)) = rest.split_once('"')
      {
        let js_path = path.with_file_name(href);
        match fs::read_to_string(&js_path) {
          Ok(js) => {
            // todo: doesn't handle data-deferred etc
            if rhs.contains("defer") {
              deferred_js.push('\n');
              deferred_js.push_str(&js);
            } else {
              println!("<script>\n{js}\n</script>")
            }
          }
          Err(e) => {
            eprintln!("Failed to read {}: {e}", js_path.display());
            exit(1);
          }
        }
      } else if tag.eq_ignore_ascii_case("</body>") {
        if !deferred_js.is_empty() {
          println!("<script>{deferred_js}</script>")
        }

        println!("{tag}");
      } else {
        println!("{tag}");
      }
    }
  }
}
