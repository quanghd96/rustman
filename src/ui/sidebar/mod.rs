pub mod collections;
pub mod environments;
pub mod history;
pub mod undo;

use crate::ui::theme::{SPACE_MD, TEXT_CAPTION};
use crate::ui::tree_label::Face;

/// Width of a method label and the gap before the request name or URL.
fn method_label_width(method: &str) -> f32 {
    let width: f32 = method.chars().map(|c| Face::Mono.advance(c, TEXT_CAPTION)).sum();
    width.ceil() + SPACE_MD
}
