use std::{
    fs,
    path::{Component, Path, PathBuf},
};

const WIKI_ROOT: &str = "wiki";

pub struct ExecResult {
    pub new_cwd: String,
    pub output_html: String,
    pub clear_screen: bool,
    pub redirect_home: bool,
}

fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Normalize a relative wiki path (using forward slashes, never escaping root).
fn normalize_rel(cwd: &str, arg: &str) -> Vec<String> {
    let arg_clean = arg.trim().replace('\\', "/");
    let mut parts: Vec<String> = if arg_clean.starts_with('/') {
        Vec::new()
    } else {
        cwd.split('/')
            .filter(|s| !s.is_empty() && *s != ".")
            .map(|s| s.to_string())
            .collect()
    };

    for seg in arg_clean.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other.to_string()),
        }
    }
    parts
}

/// Resolve segments case-insensitively inside WIKI_ROOT, preventing any path traversal.
fn resolve_case_insensitive(segments: &[String], allow_txt_omission: bool) -> Option<(PathBuf, Vec<String>)> {
    let root = Path::new(WIKI_ROOT);
    let mut cur = root.to_path_buf();
    let mut canonical_segs = Vec::new();

    for (i, seg) in segments.iter().enumerate() {
        // Guard against any path traversal components
        let p = Path::new(seg);
        if p.components().count() != 1 || !matches!(p.components().next(), Some(Component::Normal(_))) {
            return None;
        }

        let entries = fs::read_dir(&cur).ok()?;
        let seg_lower = seg.to_lowercase();
        let seg_with_txt = if allow_txt_omission && i + 1 == segments.len() && !seg_lower.ends_with(".txt") {
            Some(format!("{seg_lower}.txt"))
        } else {
            None
        };

        let mut matched: Option<(PathBuf, String)> = None;
        for entry in entries.flatten() {
            let name = match entry.file_name().into_string() {
                Ok(n) => n,
                Err(_) => continue,
            };
            if name.starts_with('.') {
                continue;
            }
            let name_lower = name.to_lowercase();
            if name_lower == seg_lower || seg_with_txt.as_deref() == Some(name_lower.as_str()) {
                matched = Some((entry.path(), name));
                break;
            }
        }

        let (next_path, actual_name) = matched?;
        cur = next_path;
        canonical_segs.push(actual_name);
    }

    Some((cur, canonical_segs))
}

pub fn format_prompt(cwd: &str) -> String {
    if cwd.is_empty() {
        "C:\\WIKI>".to_string()
    } else {
        format!("C:\\WIKI\\{}>", cwd.replace('/', "\\"))
    }
}

pub fn render_prompt_echo(prompt: &str, cmd: &str, output: &str, is_err: bool) -> String {
    let cls = if is_err { "term-err" } else { "term-out" };
    format!(
        "<div class=\"term-cmd\"><span class=\"term-prompt-echo\">{}</span> {}</div><pre class=\"{cls}\">{}</pre>",
        escape_html(prompt),
        escape_html(cmd),
        escape_html(output)
    )
}

pub fn render_zork_echo(cmd: &str, output: &str) -> String {
    render_prompt_echo("ZORK>", cmd, output, false)
}

fn list_dir_html(cwd: &str) -> String {
    let segs: Vec<String> = cwd
        .split('/')
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();

    let Some((dir_path, _)) = resolve_case_insensitive(&segs, false) else {
        return "<pre class=\"term-err\">ERROR: DIRECTORY NOT FOUND.</pre>".to_string();
    };

    let Ok(entries) = fs::read_dir(&dir_path) else {
        return "<pre class=\"term-err\">ERROR: UNABLE TO READ DIRECTORY.</pre>".to_string();
    };

    let mut dirs = Vec::new();
    let mut files = Vec::new();

    for entry in entries.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.is_dir() {
            dirs.push(name);
        } else if meta.is_file() {
            files.push((name, meta.len()));
        }
    }

    dirs.sort();
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let display_path = if cwd.is_empty() {
        "C:\\WIKI".to_string()
    } else {
        format!("C:\\WIKI\\{}", cwd.replace('/', "\\"))
    };

    let escaped_cwd = escape_html(cwd);
    let mut out = Vec::new();
    out.push(format!(" DIRECTORY OF {}", escape_html(&display_path)));
    out.push(String::new());
    if !cwd.is_empty() {
        out.push(format!(
            "  &lt;DIR&gt;          <a href=\"#\" class=\"term-link\" hx-post=\"/wiki/exec\" hx-vals='{{\"cmd\":\"CD ..\",\"cwd\":\"{escaped_cwd}\"}}' hx-target=\"#terminal-output\" hx-swap=\"beforeend\" hx-on::after-request=\"window.scrollTerm()\">..</a>"
        ));
    }
    for d in &dirs {
        let ed = escape_html(d);
        out.push(format!(
            "  &lt;DIR&gt;          <a href=\"#\" class=\"term-link\" hx-post=\"/wiki/exec\" hx-vals='{{\"cmd\":\"CD {ed}\",\"cwd\":\"{escaped_cwd}\"}}' hx-target=\"#terminal-output\" hx-swap=\"beforeend\" hx-on::after-request=\"window.scrollTerm()\">{ed}</a>"
        ));
    }
    for (f, size) in &files {
        let ef = escape_html(f);
        out.push(format!(
            "  {:>10} B   <a href=\"#\" class=\"term-link\" hx-post=\"/wiki/exec\" hx-vals='{{\"cmd\":\"OPEN {ef}\",\"cwd\":\"{escaped_cwd}\"}}' hx-target=\"#terminal-output\" hx-swap=\"beforeend\" hx-on::after-request=\"window.scrollTerm()\">{ef}</a>",
            size
        ));
    }
    out.push(String::new());
    out.push(format!("  {} DIR(S), {} FILE(S)", dirs.len(), files.len()));
    format!("<pre class=\"term-out\">{}</pre>", out.join("\n"))
}

pub fn complete_entries(cwd: &str, prefix: &str, dirs_only: bool, files_only: bool) -> Vec<String> {
    let segs: Vec<String> = cwd
        .split('/')
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();

    let Some((dir_path, _)) = resolve_case_insensitive(&segs, false) else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(&dir_path) else {
        return Vec::new();
    };

    let prefix_lower = prefix.to_lowercase();
    let mut matches = Vec::new();

    for entry in entries.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if dirs_only && !meta.is_dir() {
            continue;
        }
        if files_only && !meta.is_file() {
            continue;
        }
        if name.to_lowercase().starts_with(&prefix_lower) {
            matches.push(name);
        }
    }

    matches.sort();
    matches
}

pub fn execute_command(raw_cmd: &str, current_cwd: &str) -> ExecResult {
    let trimmed = raw_cmd.trim();
    let prompt = format_prompt(current_cwd);
    let echo = format!(
        "<div class=\"term-cmd\"><span class=\"term-prompt-echo\">{}</span> {}</div>",
        escape_html(&prompt),
        escape_html(trimmed)
    );

    if trimmed.is_empty() {
        return ExecResult {
            new_cwd: current_cwd.to_string(),
            output_html: echo,
            clear_screen: false,
            redirect_home: false,
        };
    }

    // Handle "cd.." without space
    let normalized_input = if trimmed.eq_ignore_ascii_case("cd..") {
        "cd ..".to_string()
    } else {
        trimmed.to_string()
    };

    let mut split = normalized_input.splitn(2, char::is_whitespace);
    let verb = split.next().unwrap_or("").to_uppercase();
    let arg = split.next().unwrap_or("").trim();

    match verb.as_str() {
        "DIR" | "LS" => {
            let target_cwd = if arg.is_empty() {
                current_cwd.to_string()
            } else {
                let segs = normalize_rel(current_cwd, arg);
                match resolve_case_insensitive(&segs, false) {
                    Some((p, canon)) if p.is_dir() => canon.join("/"),
                    _ => {
                        return ExecResult {
                            new_cwd: current_cwd.to_string(),
                            output_html: format!(
                                "{echo}<pre class=\"term-err\">ERROR: DIRECTORY NOT FOUND: {}</pre>",
                                escape_html(arg)
                            ),
                            clear_screen: false,
                            redirect_home: false,
                        };
                    }
                }
            };
            let listing_html = list_dir_html(&target_cwd);
            ExecResult {
                new_cwd: current_cwd.to_string(),
                output_html: format!("{echo}{listing_html}"),
                clear_screen: false,
                redirect_home: false,
            }
        }
        "CD" => {
            if arg.is_empty() {
                let display = if current_cwd.is_empty() {
                    "C:\\WIKI".to_string()
                } else {
                    format!("C:\\WIKI\\{}", current_cwd.replace('/', "\\"))
                };
                return ExecResult {
                    new_cwd: current_cwd.to_string(),
                    output_html: format!("{echo}<pre class=\"term-out\">{}</pre>", escape_html(&display)),
                    clear_screen: false,
                    redirect_home: false,
                };
            }
            let segs = normalize_rel(current_cwd, arg);
            match resolve_case_insensitive(&segs, false) {
                Some((path, canon)) if path.is_dir() => {
                    let new_cwd = canon.join("/");
                    ExecResult {
                        new_cwd,
                        output_html: echo,
                        clear_screen: false,
                        redirect_home: false,
                    }
                }
                _ => ExecResult {
                    new_cwd: current_cwd.to_string(),
                    output_html: format!(
                        "{echo}<pre class=\"term-err\">ERROR: THE SYSTEM CANNOT FIND THE PATH SPECIFIED: {}</pre>",
                        escape_html(arg)
                    ),
                    clear_screen: false,
                    redirect_home: false,
                },
            }
        }
        "OPEN" | "CAT" | "TYPE" | "READ" => {
            if arg.is_empty() {
                return ExecResult {
                    new_cwd: current_cwd.to_string(),
                    output_html: format!("{echo}<pre class=\"term-err\">USAGE: OPEN &lt;FILENAME.TXT&gt;</pre>"),
                    clear_screen: false,
                    redirect_home: false,
                };
            }
            let segs = normalize_rel(current_cwd, arg);
            match resolve_case_insensitive(&segs, true) {
                Some((path, _)) if path.is_file() => match fs::read_to_string(&path) {
                    Ok(content) => {
                        let img_html = path
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .and_then(|stem| {
                                let img_path = format!("public/wiki_img/{stem}.png");
                                if Path::new(&img_path).is_file() {
                                    let estem = escape_html(stem);
                                    Some(format!(
                                        "<div class=\"term-img-box\"><div class=\"term-img-hdr\">[ IMAGE ON FILE // {estem}.IMG ]</div><img class=\"term-crt-img\" src=\"/wiki_img/{estem}.png\" alt=\"{estem}\"/></div>"
                                    ))
                                } else {
                                    None
                                }
                            })
                            .unwrap_or_default();

                        ExecResult {
                            new_cwd: current_cwd.to_string(),
                            output_html: format!(
                                "{echo}<div class=\"term-doc\">{img_html}<pre class=\"term-doc-text\">{}</pre></div>",
                                escape_html(&content)
                            ),
                            clear_screen: false,
                            redirect_home: false,
                        }
                    }
                    Err(_) => ExecResult {
                        new_cwd: current_cwd.to_string(),
                        output_html: format!("{echo}<pre class=\"term-err\">ERROR: FAILED TO READ FILE.</pre>"),
                        clear_screen: false,
                        redirect_home: false,
                    },
                },
                Some((path, _)) if path.is_dir() => ExecResult {
                    new_cwd: current_cwd.to_string(),
                    output_html: format!(
                        "{echo}<pre class=\"term-err\">ERROR: '{}' IS A DIRECTORY. USE 'CD {}' TO ENTER IT.</pre>",
                        escape_html(arg),
                        escape_html(arg)
                    ),
                    clear_screen: false,
                    redirect_home: false,
                },
                _ => ExecResult {
                    new_cwd: current_cwd.to_string(),
                    output_html: format!(
                        "{echo}<pre class=\"term-err\">ERROR: FILE NOT FOUND: {} -- TYPE 'DIR' TO LIST FILES.</pre>",
                        escape_html(arg)
                    ),
                    clear_screen: false,
                    redirect_home: false,
                },
            }
        }
        "HELP" | "?" => {
            let help_text = match arg.to_uppercase().as_str() {
                "" => "\
AVAILABLE COMMANDS:
  DIR              LIST DIRECTORIES AND FILES IN CURRENT FOLDER
                   ALIASES: LS
                   USAGE: DIR [PATH]
                   EXAMPLE: DIR THE_BUDS
  CD <DIR>         ENTER A SUBFOLDER (USE 'CD ..' TO GO BACK, 'CD /' FOR ROOT)
                   USAGE: CD <DIR>
                   EXAMPLE: CD LOCATIONS
  OPEN <FILE>      OPEN AND READ A .TXT ARTICLE (.TXT EXTENSION OPTIONAL)
                   ALIASES: CAT, TYPE, READ
                   USAGE: OPEN <FILENAME>
                   EXAMPLE: OPEN MAIN_PAGE
  CLS              CLEAR TERMINAL SCREEN
                   ALIASES: CLEAR
                   USAGE: CLS
  WHOAMI           DISPLAY CURRENT TERMINAL OPERATOR
                   ALIASES: LOGIN
                   USAGE: WHOAMI
  SNAKE            LAUNCH SNAKE.EXE ON THE PHOSPHOR GRID
                   USAGE: SNAKE
  EXIT             DISCONNECT AND RETURN TO TWO BUDS TV
                   ALIASES: HOME, QUIT
                   USAGE: EXIT

TYPE 'HELP <COMMAND>' FOR MORE DETAIL ON ANY COMMAND.",
                "DIR" | "LS" => "\
DIR - LIST DIRECTORY CONTENTS
ALIASES: LS
USAGE: DIR [PATH]
  With no argument, lists the current folder. With a path, lists that folder
  instead (relative or absolute, case-insensitive).
EXAMPLES:
  DIR
  DIR THE_BUDS
  DIR /LOCATIONS",
                "CD" => "\
CD - CHANGE DIRECTORY
USAGE: CD <DIR>
  Enter a subfolder. 'CD ..' goes back one level, 'CD /' returns to the wiki
  root. With no argument, prints the current path.
EXAMPLES:
  CD LOCATIONS
  CD ..
  CD /",
                "OPEN" | "CAT" | "TYPE" | "READ" => "\
OPEN - READ AN ARTICLE
ALIASES: CAT, TYPE, READ
USAGE: OPEN <FILENAME>
  Open and read a .TXT article. The .TXT extension is optional and lookup is
  case-insensitive. If an image is on file for the article, it is shown
  alongside the text.
EXAMPLES:
  OPEN MAIN_PAGE
  OPEN THE_BUDS/PROFILE.TXT
  TYPE README",
                "CLS" | "CLEAR" => "\
CLS - CLEAR THE SCREEN
ALIASES: CLEAR
USAGE: CLS
  Erases the terminal screen and returns a fresh prompt.",
                "WHOAMI" | "LOGIN" => "\
WHOAMI - OPERATOR IDENTIFICATION
ALIASES: LOGIN
USAGE: WHOAMI
  Displays the current terminal operator and archive access level.",
                "SNAKE" => "\
SNAKE - PHOSPHOR SNAKE GAME
USAGE: SNAKE
  Launch SNAKE.EXE inside the terminal. Steer with the ARROW KEYS or WASD,
  eat the red markers to grow and speed up, and do not hit the walls or
  yourself. SPACE pauses, R restarts, ESC (or Q) quits back to the archive.
EXAMPLE:
  SNAKE",
                "EXIT" | "HOME" | "QUIT" => "\
EXIT - DISCONNECT
ALIASES: HOME, QUIT
USAGE: EXIT
  Disconnects the terminal and returns to TWO BUDS TV.",
                other => &format!(
                    "ERROR: NO HELP AVAILABLE FOR '{}'. VALID TOPICS: DIR, CD, OPEN, CLS, WHOAMI, SNAKE, EXIT.",
                    other
                ),
            };
            ExecResult {
                new_cwd: current_cwd.to_string(),
                output_html: format!("{echo}<pre class=\"term-out\">{}</pre>", escape_html(help_text)),
                clear_screen: false,
                redirect_home: false,
            }
        }
        "CLS" | "CLEAR" => ExecResult {
            new_cwd: current_cwd.to_string(),
            output_html: String::new(),
            clear_screen: true,
            redirect_home: false,
        },
        "WHOAMI" | "LOGIN" => {
            let info = "\
OPERATOR : TWO BUDS ARCHIVIST
ACCESS   : LEVEL 5 // TOP SECRET
ARCHIVE  : TWO BUDS INTELLIGENCE DATABASE";
            ExecResult {
                new_cwd: current_cwd.to_string(),
                output_html: format!("{echo}<pre class=\"term-out\">{}</pre>", escape_html(info)),
                clear_screen: false,
                redirect_home: false,
            }
        }
        "EXIT" | "HOME" | "QUIT" => ExecResult {
            new_cwd: current_cwd.to_string(),
            output_html: format!("{echo}<pre class=\"term-out\">DISCONNECTING TERMINAL...</pre>"),
            clear_screen: false,
            redirect_home: true,
        },
        _ => ExecResult {
            new_cwd: current_cwd.to_string(),
            output_html: format!(
                "{echo}<pre class=\"term-err\">ERROR: UNKNOWN COMMAND '{}' -- TYPE 'HELP' FOR AVAILABLE COMMANDS.</pre>",
                escape_html(&verb)
            ),
            clear_screen: false,
            redirect_home: false,
        },
    }
}
