use std::fmt;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::{ExitCode, exit};

const CSS_PREFIX: &str = "<link rel=\"stylesheet\" href=\"";
const JS_PREFIX: &str = "<script src=\"";

#[derive(Debug)]
enum InlayError {
  NotAFile(PathBuf),
  Open { path: PathBuf, source: io::Error },
  Read { path: PathBuf, source: io::Error },
  Write(io::Error),
}

impl fmt::Display for InlayError {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    match self {
      InlayError::NotAFile(p) => write!(f, "{} is not a file", p.display()),
      InlayError::Open { path, source } => write!(f, "failed to open {}: {source}", path.display()),
      InlayError::Read { path, source } => {
        write!(f, "failed to read {}: {source}", path.display())
      }
      InlayError::Write(e) => write!(f, "failed to write output: {e}"),
    }
  }
}

fn inlay(path: &Path, out: &mut impl Write) -> Result<(), InlayError> {
  if !path.is_file() {
    return Err(InlayError::NotAFile(path.to_path_buf()));
  }

  let reader = match File::open(path) {
    Ok(f) => BufReader::new(f),
    Err(e) => {
      return Err(InlayError::Open {
        path: path.to_path_buf(),
        source: e,
      });
    }
  };

  let mut deferred_js = String::new();

  for line in reader.lines() {
    let l = match line {
      Ok(l) => l,
      Err(e) => {
        return Err(InlayError::Read {
          path: path.to_path_buf(),
          source: e,
        });
      }
    };

    let tag = l.trim();
    if let Some(rest) = tag.strip_prefix(CSS_PREFIX)
      && let Some((href, _)) = rest.split_once('"')
    {
      let css_path = path.with_file_name(href);
      let css = match fs::read_to_string(&css_path) {
        Ok(css) => css,
        Err(e) => {
          return Err(InlayError::Read {
            path: css_path,
            source: e,
          });
        }
      };

      if let Err(e) = writeln!(out, "<style>\n{css}\n</style>") {
        return Err(InlayError::Write(e));
      }
    } else if let Some(rest) = tag.strip_prefix(JS_PREFIX)
      && let Some((href, rhs)) = rest.split_once('"')
    {
      let js_path = path.with_file_name(href);
      let js = match fs::read_to_string(&js_path) {
        Ok(js) => js,
        Err(e) => {
          return Err(InlayError::Read {
            path: js_path,
            source: e,
          });
        }
      };

      // @todo: doesn't handle data-deferred etc
      if rhs.contains("defer") {
        deferred_js.push('\n');
        deferred_js.push_str(&js);
      } else if let Err(e) = writeln!(out, "<script>\n{js}\n</script>") {
        return Err(InlayError::Write(e));
      }
    } else if tag.eq_ignore_ascii_case("</body>") {
      // @todo: what if there is no closing </body> tag?
      if !deferred_js.is_empty()
        && let Err(e) = writeln!(out, "<script>{deferred_js}</script>")
      {
        return Err(InlayError::Write(e));
      }

      if let Err(e) = writeln!(out, "{tag}") {
        return Err(InlayError::Write(e));
      }
    } else if let Err(e) = writeln!(out, "{tag}") {
      return Err(InlayError::Write(e));
    }
  }

  Ok(())
}

fn main() -> ExitCode {
  let args = std::env::args().skip(1);

  if args.len() == 0 {
    eprintln!("inlay needs at least one path to an HTML file.");
    return ExitCode::FAILURE;
  }

  let stdout = io::stdout();
  let mut out = BufWriter::with_capacity(64 * 1024, stdout.lock());
  for arg in args {
    let path = Path::new(&arg);

    if let Err(e) = inlay(path, &mut out) {
      eprintln!("{}: {e}", path.display());
      return ExitCode::FAILURE;
    }

    if let Err(e) = out.flush() {
      eprintln!("Error on output flush for file {}: {e}", path.display());
      return ExitCode::FAILURE;
    }
  }

  ExitCode::SUCCESS
}
