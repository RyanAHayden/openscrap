//! The projects opened and saved last, listed in the File menu and kept between starts.

use std::path::{Path, PathBuf};

use super::App;
use super::commands::Command;
use super::save::{self, Next, replace_file};

/// How many the list holds, as in the original.
pub const MOST: usize = 10;

/// A path longer than this is shown with its middle left out.
const LONGEST: usize = 30;

/// The File menu's rows for the list, first to last. A row is shown while the list has a project
/// for it, under that project's name.
pub static ROWS: [Command; MOST] = [
    row::<0>(),
    row::<1>(),
    row::<2>(),
    row::<3>(),
    row::<4>(),
    row::<5>(),
    row::<6>(),
    row::<7>(),
    row::<8>(),
    row::<9>(),
];

const fn row<const AT: usize>() -> Command {
    Command::new("Recent project", "Open this scrapbook").on_app(open::<AT>, listed::<AT>)
}

fn listed<const AT: usize>(app: &App) -> bool {
    AT < app.recent.projects.len()
}

fn open<const AT: usize>(app: &mut App) {
    if let Some(file) = app.recent.projects.get(AT).cloned() {
        save::ask(app, Next::Open(file));
    }
}

/// The recent projects, the last one opened or saved first.
#[derive(Debug, Clone, Default)]
pub struct Recent {
    /// The file they are kept in, a path on each line; `None` keeps them only while the app runs.
    file: Option<PathBuf>,
    projects: Vec<PathBuf>,
}

impl Recent {
    /// The list kept in this file, which need not be there yet.
    pub fn kept_in(file: PathBuf) -> Recent {
        let projects = read(&file);
        Recent { file: Some(file), projects }
    }

    /// The user's own list, beside the settings file.
    pub fn for_user() -> Recent {
        let settings = crate::features::settings_path();
        settings.map(|file| Recent::kept_in(file.with_file_name("recent"))).unwrap_or_default()
    }

    /// The project files, the last one opened or saved first.
    pub fn projects(&self) -> &[PathBuf] {
        &self.projects
    }

    /// The rows the File menu shows: a number and the project file's path, shortened.
    pub fn names(&self) -> Vec<String> {
        let numbered = self.projects.iter().enumerate();
        numbered.map(|(at, project)| format!("{} {}", at + 1, shortened(project))).collect()
    }

    /// Put this project file first.
    pub fn add(&mut self, project: &Path) {
        let project = std::path::absolute(project).unwrap_or(project.to_path_buf());
        self.change(|projects| {
            projects.retain(|other| *other != project);
            projects.insert(0, project);
            projects.truncate(MOST);
        });
    }

    /// Take this project file off the list.
    pub fn remove(&mut self, project: &Path) {
        self.change(|projects| projects.retain(|other| other != project));
    }

    fn change(&mut self, change: impl FnOnce(&mut Vec<PathBuf>)) {
        // Another openscrap window may have added to it.
        if let Some(file) = self.file.as_ref().filter(|file| file.exists()) {
            self.projects = read(file);
        }
        change(&mut self.projects);
        let Some(file) = &self.file else { return };
        // A path that is no text, or has a line break in it, cannot be kept: it is listed until
        // the app closes.
        let lines = self.projects.iter().filter_map(|project| project.to_str());
        let text: String =
            lines.filter(|line| !line.contains('\n')).map(|line| format!("{line}\n")).collect();
        let folder = file.parent().unwrap_or(Path::new(""));
        let written =
            std::fs::create_dir_all(folder).and_then(|()| replace_file(file, text.as_bytes()));
        if let Err(why) = written {
            eprintln!("cannot keep the recent projects in {}: {why}", file.display());
        }
    }
}

fn read(file: &Path) -> Vec<PathBuf> {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    text.lines().filter(|line| !line.is_empty()).take(MOST).map(PathBuf::from).collect()
}

/// A path as the original's menu writes it: a long one keeps its first folder and as much of its
/// end as fits, `/home/.../Trip/Trip.sbm`.
pub fn shortened(path: &Path) -> String {
    let whole = path.display().to_string();
    if whole.chars().count() <= LONGEST {
        return whole;
    }
    let mark = std::path::MAIN_SEPARATOR;
    // The separators of a leading `/` or `C:\` belong to the start.
    let Some(root) = whole.find(mark) else { return whole };
    let Some(first) = whole[root + 1..].find(mark).map(|at| root + 1 + at) else { return whole };
    let start = &whole[..=first];
    let rest = &whole[first + 1..];
    let mut ends = rest.match_indices(mark).map(|(at, _)| &rest[at..]);
    let room = LONGEST.saturating_sub(start.chars().count() + 3);
    // The longest end that fits, else the file's name alone.
    match ends.clone().find(|end| end.chars().count() <= room).or(ends.next_back()) {
        Some(end) => format!("{start}...{end}"),
        None => whole,
    }
}
