//! What the treemap says about the block under the pointer: its name and size, then the path as
//! steps from folder to folder.

use std::sync::Arc;

use eframe::egui::{
    self, Align2, Color32, FontId, Galley, Painter, Pos2, Rect, Stroke, StrokeKind, Ui, Vec2, vec2,
};
use fluent_zero::t;

use crate::{arena::FileArenaSnapshot, colors, gui::fonts::semibold};

/// The card's width, whatever it says, so that it doesn't change from block to block.
const WIDTH: f32 = 330.0;
/// The room of the block's color or icon, left of its name.
const MARK: f32 = 18.0;
/// The height of a line of the path.
const LINE: f32 = 18.0;
/// The most lines a path takes; past it, folders in its middle are left out.
const MOST_LINES: usize = 3;
/// The room of the arrow between two folders.
const ARROW: f32 = 16.0;

/// The block under the pointer.
pub struct Hovered {
    /// A file or a folder, or how many small files the block stands for.
    name: String,
    size: u64,
    /// Its share of the scan, from 0 to 1.
    share: f64,
    /// The files' color; a folder has its icon instead.
    color: Option<Color32>,
    /// The folders it is in, from the scan's.
    folders: Vec<String>,
}

impl Hovered {
    /// The block of `node_idx`, or, with `small_files`, of those in it that share one:
    /// what they are called and their size.
    pub fn new(
        snapshot: &FileArenaSnapshot,
        node_idx: u32,
        small_files: Option<(String, u64)>,
        color: Color32,
    ) -> Self {
        let nodes = &snapshot.nodes;
        let name = |idx: u32| {
            let node = &nodes[idx as usize];
            let name = snapshot.string_pool.get(node.name_id).unwrap_or("");
            // The scan's folder is named by its whole path, which the header has already
            if node.parent_opt().is_none() {
                let path = crate::arena::clean_unc_path(name);
                crate::gui::chrome::last_part(&path).to_owned()
            } else {
                name.to_owned()
            }
        };
        let up = |&idx: &u32| nodes[idx as usize].parent_opt();
        let folders = std::iter::successors(Some(node_idx), up);
        let mut folders: Vec<String> = folders
            .skip(usize::from(small_files.is_none()))
            .map(name)
            .collect();
        folders.reverse();

        let is_folder = small_files.is_none() && nodes[node_idx as usize].is_directory();
        let (name, size) =
            small_files.unwrap_or_else(|| (name(node_idx), nodes[node_idx as usize].size));
        #[allow(clippy::cast_precision_loss)]
        let share = size as f64 / nodes[0].size.max(1) as f64;
        Self {
            name,
            size,
            share,
            color: (!is_folder).then_some(color),
            folders,
        }
    }

    /// Shows the card at the pointer.
    pub fn show(&self, ui: &Ui) {
        egui::Tooltip::always_open(
            ui.ctx().clone(),
            ui.layer_id(),
            egui::Id::unique("treemap_tooltip"),
            egui::PopupAnchor::Pointer,
        )
        .gap(14.0)
        .show(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            self.title(ui);
            if !self.folders.is_empty() {
                self.path(ui);
            }
        });
    }

    /// The name, over two lines at most, and under it the size and its share of the scan.
    fn title(&self, ui: &mut Ui) {
        let painter = ui.painter().clone();
        let ink = ui.visuals().strong_text_color();
        let font = semibold(14.0);
        let name = two_lines(&painter, &self.name, &font, ink, WIDTH - MARK);

        let (rect, _) = ui.allocate_exact_size(vec2(WIDTH, name.size().y), egui::Sense::hover());
        let first_line = name.rows.first().map_or(LINE, |row| row.size.y);
        let mark = rect.min + vec2(5.0, first_line / 2.0);
        if let Some(color) = self.color {
            let mark = Rect::from_center_size(mark, Vec2::splat(10.0));
            let edge = Stroke::new(1.0, ink.gamma_multiply(0.35));
            painter.rect(mark, 3.0, color, edge, StrokeKind::Inside);
        } else {
            painter.text(
                mark,
                Align2::CENTER_CENTER,
                "📁",
                FontId::proportional(13.0),
                colors::get_ink_weak(),
            );
        }
        painter.galley(rect.min + vec2(MARK, 0.0), name, ink);

        let (rect, _) = ui.allocate_exact_size(vec2(WIDTH, LINE), egui::Sense::hover());
        let size = prettier_bytes::ByteFormatter::new()
            .format(self.size)
            .to_string();
        let at = rect.left_center() + vec2(MARK, 0.0);
        let size = painter.text(at, Align2::LEFT_CENTER, size, semibold(13.0), ink);
        painter.text(
            size.right_center() + vec2(8.0, 0.0),
            Align2::LEFT_CENTER,
            t!("details-share", { "share" => share_text(self.share) }),
            FontId::proportional(12.0),
            colors::get_ink_weak(),
        );
    }

    fn path(&self, ui: &mut Ui) {
        ui.add_space(3.0);
        let (rect, _) = ui.allocate_exact_size(vec2(WIDTH, 1.0), egui::Sense::hover());
        let line = Stroke::new(1.0, colors::get_stroke_border());
        ui.painter().hline(rect.x_range(), rect.center().y, line);
        ui.add_space(3.0);

        let painter = ui.painter().clone();
        let ink = ui.visuals().strong_text_color();
        let steps = lay_steps(&painter, &self.folders, ink, WIDTH);
        #[allow(clippy::cast_precision_loss)]
        let height = steps.last().map_or(0, |step| step.line + 1) as f32 * LINE;
        let (rect, _) = ui.allocate_exact_size(vec2(WIDTH, height), egui::Sense::hover());
        for step in steps {
            step.paint(&painter, rect.min);
        }
    }
}

/// A folder in the path, and where it goes.
struct Step {
    line: usize,
    x: f32,
    name: Arc<Galley>,
    /// Whether another folder comes after it.
    arrow: bool,
}

impl Step {
    fn paint(self, painter: &Painter, origin: Pos2) {
        #[allow(clippy::cast_precision_loss)]
        let middle = origin + vec2(self.x, (self.line as f32 + 0.5) * LINE);
        let size = self.name.size();
        if self.arrow {
            painter.text(
                middle + vec2(size.x + ARROW / 2.0, 0.0),
                Align2::CENTER_CENTER,
                "⏵",
                FontId::proportional(8.0),
                colors::get_ink_weak(),
            );
        }
        painter.galley(
            middle - vec2(0.0, size.y / 2.0),
            self.name,
            colors::get_ink_weak(),
        );
    }
}

/// Lays a path out in lines no wider than `width`, broken only between folders. The last folder,
/// which the block is in, has the color `ink`. Where [`MOST_LINES`] isn't enough, folders after the
/// first are left out: the end of a path says more about a file than its middle.
fn lay_steps(painter: &Painter, folders: &[String], ink: Color32, width: f32) -> Vec<Step> {
    let font = FontId::proportional(12.0);
    let weak = colors::get_ink_weak();
    let last = folders.len().saturating_sub(1);
    let names: Vec<Arc<Galley>> = folders
        .iter()
        .enumerate()
        .map(|(at, name)| {
            let (ink, most) = if at == last {
                (ink, width)
            } else {
                (weak, width * 0.6)
            };
            one_line(painter, name, &font, ink, most)
        })
        .collect();

    // The first folder and the last always stay
    for left_out in 0..last.max(1) {
        let mut shown = names.clone();
        if left_out > 0 {
            let more = painter.layout_no_wrap("…".to_owned(), font.clone(), weak);
            shown.splice(1..=left_out, [more]);
        }
        let steps = break_lines(shown, width);
        let lines = steps.last().map_or(0, |step| step.line + 1);
        if lines <= MOST_LINES || left_out + 2 > last {
            return steps;
        }
    }
    Vec::new()
}

/// Places names one after another, in as many lines as they take.
fn break_lines(names: Vec<Arc<Galley>>, width: f32) -> Vec<Step> {
    let count = names.len();
    let (mut line, mut x) = (0, 0.0);
    names
        .into_iter()
        .enumerate()
        .map(|(index, name)| {
            let arrow = index + 1 < count;
            // An arrow at the end of a line needs no gap after it
            let room = name.size().x + if arrow { ARROW - 4.0 } else { 0.0 };
            if x > 0.0 && x + room > width {
                line += 1;
                x = 0.0;
            }
            let step = Step {
                line,
                x,
                name,
                arrow,
            };
            x += step.name.size().x + ARROW;
            step
        })
        .collect()
}

/// A part of the scan as a percentage; what is too small for one says so.
fn share_text(share: f64) -> String {
    let percent = share * 100.0;
    if percent > 0.0 && percent < 0.1 {
        "<0.1%".to_owned()
    } else {
        format!("{percent:.1}%")
    }
}

/// `text` on one line, shortened to `width`.
fn one_line(
    painter: &Painter,
    text: &str,
    font: &FontId,
    color: Color32,
    width: f32,
) -> Arc<Galley> {
    let lay = |text: &str| painter.layout_no_wrap(text.to_owned(), font.clone(), color);
    let whole = lay(text);
    if whole.size().x <= width {
        return whole;
    }
    lay(&cut_middle(text, |text| lay(text).size().x <= width))
}

/// `text` over as many as two lines of `width`, shortened if that isn't enough.
fn two_lines(
    painter: &Painter,
    text: &str,
    font: &FontId,
    color: Color32,
    width: f32,
) -> Arc<Galley> {
    let lay = |text: &str| painter.layout(text.to_owned(), font.clone(), color, width);
    let whole = lay(text);
    if whole.rows.len() <= 2 {
        return whole;
    }
    lay(&cut_middle(text, |text| lay(text).rows.len() <= 2))
}

/// The most of `text` that `fits` with its middle left out: a name's end, with its number, version
/// or extension, often says more.
fn cut_middle(text: &str, fits: impl Fn(&str) -> bool) -> String {
    let chars: Vec<char> = text.chars().collect();
    let cut = |keep: usize| {
        let tail = keep * 2 / 5;
        let head: String = chars[..keep - tail].iter().collect();
        let tail: String = chars[chars.len() - tail..].iter().collect();
        format!("{}…{}", head.trim_end(), tail.trim_start())
    };
    let (mut low, mut high) = (0, chars.len().saturating_sub(1));
    while low < high {
        let middle = (low + high).div_ceil(2);
        if fits(&cut(middle)) {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    cut(low)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{FileNode, NodeStorage, StringPool};

    /// Folders "/data/home", "a" and "b", one in the other, and a file of 1 of the scan's 4 bytes.
    fn snapshot() -> FileArenaSnapshot {
        let mut pool = StringPool::new();
        let mut nodes: Vec<FileNode> = ["/data/home", "a", "b", "file.txt"]
            .iter()
            .zip([None, Some(0), Some(1), Some(2)])
            .map(|(name, parent)| {
                let name = pool.get_or_insert(name.as_bytes());
                FileNode::new(name, parent, parent != Some(2), false, 0, 0)
            })
            .collect();
        for (node, size) in nodes.iter_mut().zip([4, 2, 2, 1]) {
            node.size = size;
        }
        FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            dir_counts: Arc::new(crate::arena::precompute_dir_counts(&nodes)),
            nodes: Arc::new(NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
        }
    }

    #[test]
    fn a_block_is_in_the_folders_above_it() {
        let snapshot = snapshot();
        let file = Hovered::new(&snapshot, 3, None, Color32::RED);
        assert_eq!((file.name.as_str(), file.size), ("file.txt", 1));
        assert_eq!(file.folders, ["home", "a", "b"]);
        assert_eq!(share_text(file.share), "25.0%");
        assert_eq!(file.color, Some(Color32::RED));

        // Small files are in the folder the block has
        let rest = Some(("7 files".to_owned(), 2));
        let rest = Hovered::new(&snapshot, 2, rest, Color32::RED);
        assert_eq!((rest.name.as_str(), rest.size), ("7 files", 2));
        assert_eq!(rest.folders, ["home", "a", "b"]);
        assert_eq!(rest.color, Some(Color32::RED));

        let root = Hovered::new(&snapshot, 0, None, Color32::RED);
        assert_eq!((root.name.as_str(), root.color), ("home", None));
        assert_eq!(root.folders, [""; 0]);
    }

    #[test]
    fn shares_too_small_to_tell_say_so() {
        assert_eq!(share_text(0.0), "0.0%");
        assert_eq!(share_text(0.000_1), "<0.1%");
        assert_eq!(share_text(0.001), "0.1%");
        assert_eq!(share_text(1.0), "100.0%");
    }

    #[test]
    fn a_long_name_keeps_its_ends() {
        let fits = |most: usize| move |text: &str| text.chars().count() <= most;
        assert_eq!(cut_middle("abcdefghij.webm", fits(11)), "abcdef…webm");
        assert_eq!(
            cut_middle("日本語のとても長い名前.txt", fits(8)),
            "日本語のと…xt"
        );
        // Whatever the room
        for most in 0..20 {
            let _ = cut_middle("", fits(most));
            let _ = cut_middle("é", fits(most));
            let _ = cut_middle("ab c", fits(most));
        }
    }

    /// Runs `check` with a painter that has the app's fonts.
    fn with_painter(check: impl Fn(&Painter)) {
        let ctx = egui::Context::default();
        colors::setup_custom_style(&ctx, colors::ThemePreference::Dark);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| check(ui.painter()));
        output.textures_delta.clear();
    }

    fn text(steps: &[Step]) -> Vec<&str> {
        steps.iter().map(|step| step.name.text()).collect()
    }

    #[test]
    fn a_path_breaks_between_folders_and_ends_with_the_last() {
        with_painter(|painter| {
            for (depth, length) in [(1, 5), (2, 400), (3, 60), (6, 12), (12, 14), (60, 30)] {
                let folders: Vec<String> = (0..depth)
                    .map(|n| format!("{n}{}", "x".repeat(length)))
                    .collect();
                let steps = lay_steps(painter, &folders, Color32::WHITE, WIDTH);
                let shown = text(&steps);
                assert!(steps.len() <= folders.len());
                assert!(shown[0].starts_with('0'), "{shown:?}");
                let last = (depth - 1).to_string();
                assert!(shown[shown.len() - 1].starts_with(&last), "{shown:?}");
                for (index, step) in steps.iter().enumerate() {
                    assert!(step.line < MOST_LINES, "{shown:?}");
                    assert!(step.x + step.name.size().x <= WIDTH + 0.5, "{shown:?}");
                    assert_eq!(step.name.rows.len(), 1, "a name isn't broken");
                    assert_eq!(step.arrow, index + 1 < steps.len());
                }
            }
        });
    }

    #[test]
    fn only_a_path_too_long_leaves_folders_out() {
        with_painter(|painter| {
            let folders = ["home", "a", "b", "c"].map(str::to_owned);
            let steps = lay_steps(painter, &folders, Color32::WHITE, WIDTH);
            assert_eq!(text(&steps), folders);

            let folders: Vec<String> = (10..50).map(|n| format!("folder-{n}")).collect();
            let steps = lay_steps(painter, &folders, Color32::WHITE, WIDTH);
            let shown = text(&steps);
            assert_eq!(shown[..2], ["folder-10", "…"]);
            // The rest is the end of the path, without a gap
            let end = &folders[folders.len() - (shown.len() - 2)..];
            assert_eq!(shown[2..], *end);
            assert!(end.len() > 5, "in all the room there is");
        });
    }

    #[test]
    fn a_name_takes_two_lines_at_most() {
        with_painter(|painter| {
            let font = semibold(14.0);
            let lay = |text: &str| two_lines(painter, text, &font, Color32::WHITE, 300.0);
            assert_eq!(lay("short.txt").text(), "short.txt");
            for long in ["word ".repeat(60), "x".repeat(300)] {
                let name = lay(&format!("{long}.webm"));
                assert!(name.rows.len() <= 2);
                assert!(name.size().x <= 300.5);
                let end = name.text().split('…').next_back().unwrap_or_default();
                assert_eq!(end.get(end.len() - 5..), Some(".webm"));
                assert_ne!(end, name.text(), "shortened");
            }
        });
    }
}
