// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The image of the file panel: where it lies in the stage (the box it is shown in), how the wheel and a drag zoom and
//! move it, and the images of its folder, which the arrows go between. In the stage's pixels: the image's top left corner
//! (x, y), and how many of them one pixel of the image takes (scale). As gasho-web's `lib/image-preview` (zoom.ts,
//! images.ts), from the Image Preview plugin 1.1.0 (4rtofl/Gasho.Epic#222).

use crate::{
    file_text::{base_name, join_path, parent_path},
    state::DirEntry,
    trial::MORE_IMAGES,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub scale: f32,
    pub x: f32,
    pub y: f32,
}

/// The most an image is magnified: one of its pixels as 32 × 32.
pub const MAX_SCALE: f32 = 32.;

/// The images gasho-daemon sends as pictures. It sends an SVG as text, which the panel shows as text.
pub const IMAGE_EXTENSIONS: [&str; 8] = ["png", "jpg", "jpeg", "gif", "webp", "avif", "bmp", "ico"];

/// The attached images gasho-hub gives as pictures (`/media/`, by the types gasho-daemon tells): an ICO is a file
/// to save, and an SVG a picture.
pub const ATTACHED_IMAGE_EXTENSIONS: [&str; 8] = ["png", "jpg", "jpeg", "gif", "webp", "avif", "bmp", "svg"];

/// Whether a file the user sent as `name` opens as an image to be zoomed.
pub fn is_attached_image(name: &str) -> bool {
    has_extension(name, &ATTACHED_IMAGE_EXTENSIONS) || is_more_image(name)
}

/// Whether the file at `path` is shown as an image by the trial feature [`MORE_IMAGES`].
pub fn is_more_image(path: &str) -> bool {
    has_extension(base_name(path), &MORE_IMAGES)
}

fn has_extension(name: &str, extensions: &[&str]) -> bool {
    name.rsplit_once('.')
        .is_some_and(|(_, ext)| extensions.iter().any(|kind| ext.eq_ignore_ascii_case(kind)))
}

/// The scale at which the whole image fits in the stage. An image smaller than the stage keeps its own size.
pub fn fit_scale(image: Size, stage: Size) -> f32 {
    1f32.min(stage.width / image.width).min(stage.height / image.height)
}

/// The whole image, in the middle of the stage.
pub fn fit_view(image: Size, stage: Size) -> View {
    place(
        View {
            scale: fit_scale(image, stage),
            x: 0.,
            y: 0.,
        },
        image,
        stage,
    )
}

/// Zooms by `factor` about `at`, which stays over the same point of the image, then moves by `by`. The image does not get
/// smaller than it fits, nor larger than [`MAX_SCALE`].
pub fn move_view(view: View, image: Size, stage: Size, factor: f32, at: Point, by: Point) -> View {
    let scale = (view.scale * factor).max(fit_scale(image, stage)).min(MAX_SCALE);
    let k = scale / view.scale;
    place(
        View {
            scale,
            x: at.x - (at.x - view.x) * k + by.x,
            y: at.y - (at.y - view.y) * k + by.y,
        },
        image,
        stage,
    )
}

/// Across the stage, an image narrower than it lies in the middle; a wider one cannot be dragged to leave a gap at an
/// edge. The same up and down.
fn place(view: View, image: Size, stage: Size) -> View {
    let axis = |pos: f32, size: f32, room: f32| {
        if size <= room {
            (room - size) / 2.
        } else {
            pos.clamp(room - size, 0.)
        }
    };
    View {
        scale: view.scale,
        x: axis(view.x, image.width * view.scale, stage.width),
        y: axis(view.y, image.height * view.scale, stage.height),
    }
}

/// Whether `next` differs from `view` by more than a rounding error: the fitted image can be wider than the stage by
/// one, which lets a drag move it by a hair.
pub fn changed(view: View, next: View) -> bool {
    next.scale != view.scale || (next.x - view.x).abs() > 0.01 || (next.y - view.y).abs() > 0.01
}

/// Whether the image is larger than the stage, so that a drag moves it.
pub fn movable(view: View, image: Size, stage: Size) -> bool {
    image.width * view.scale > stage.width + 0.5 || image.height * view.scale > stage.height + 0.5
}

/// The pixels of one line of a wheel that turns in lines: a mouse's notch, three lines, is about 100 px, as a browser
/// gives it.
pub const WHEEL_LINE: f32 = 100. / 3.;

/// How much a turn of the wheel zooms, by `up`: how far it turned toward the top, in pixels. A notch of a mouse's
/// wheel (about 100 px) zooms by about 13 %. With Ctrl (`pinch`), as a browser gives a trackpad's pinch in steps of a
/// few pixels, it zooms five times as much for each pixel. One event zooms at most twice or half.
pub fn wheel_factor(up: f32, pinch: bool) -> f32 {
    2f32.powf((up * if pinch { 0.01 } else { 0.002 }).clamp(-1., 1.))
}

/// Whether the file panel shows the file at `path` as an image to be zoomed.
pub fn is_previewed_image(path: &str) -> bool {
    has_extension(base_name(path), &IMAGE_EXTENSIONS) || is_more_image(path)
}

/// The images in `entries`, the listing of the folder of `path`, in their order; and where `path` is among them.
pub fn folder_images(path: &str, entries: &[DirEntry]) -> (Vec<String>, Option<usize>) {
    let folder = parent_path(path);
    let paths: Vec<String> = entries
        .iter()
        .filter(|entry| entry.kind == "file" && !entry.outside && is_previewed_image(&entry.name))
        .map(|entry| join_path(folder, &entry.name))
        .collect();
    let index = paths.iter().position(|p| p == path);
    (paths, index)
}

/// The image `by` steps from the one at `index` (-1: the one before), or none past either end.
pub fn step_image(paths: &[String], index: usize, by: isize) -> Option<&str> {
    index
        .checked_add_signed(by)
        .filter(|&to| to != index)
        .and_then(|to| paths.get(to))
        .map(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    const STAGE: Size = Size {
        width: 400.,
        height: 300.,
    };

    fn entry(name: &str, kind: &str) -> DirEntry {
        DirEntry {
            name: name.into(),
            kind: kind.into(),
            size: Some(1),
            mtime: None,
            link: false,
            outside: false,
        }
    }

    #[test]
    fn a_large_image_fits_whole_in_the_middle() {
        let image = Size {
            width: 800.,
            height: 400.,
        };
        assert_eq!(
            fit_view(image, STAGE),
            View {
                scale: 0.5,
                x: 0.,
                y: 50.
            }
        );
    }

    #[test]
    fn a_small_image_keeps_its_own_size() {
        let image = Size {
            width: 100.,
            height: 50.,
        };
        assert_eq!(
            fit_view(image, STAGE),
            View {
                scale: 1.,
                x: 150.,
                y: 125.
            }
        );
    }

    #[test]
    fn zooming_keeps_the_point_under_the_pointer() {
        let image = Size {
            width: 400.,
            height: 300.,
        };
        let fitted = fit_view(image, STAGE);
        let at = Point { x: 100., y: 75. };
        let zoomed = move_view(fitted, image, STAGE, 2., at, Point::default());
        assert_eq!(zoomed.scale, 2.);
        // The image's point (100, 75) was under the pointer, and is still.
        assert_eq!(
            (zoomed.x + 100. * zoomed.scale, zoomed.y + 75. * zoomed.scale),
            (100., 75.)
        );
        assert_eq!((zoomed.x, zoomed.y), (-100., -75.));
    }

    #[test]
    fn the_image_neither_shrinks_below_fitting_nor_grows_past_the_most() {
        let image = Size {
            width: 800.,
            height: 600.,
        };
        let fitted = fit_view(image, STAGE);
        let center = Point { x: 200., y: 150. };
        assert_eq!(move_view(fitted, image, STAGE, 0.5, center, Point::default()), fitted);
        assert_eq!(
            move_view(fitted, image, STAGE, 1000., center, Point::default()).scale,
            MAX_SCALE
        );
    }

    #[test]
    fn a_drag_moves_a_zoomed_image_but_leaves_no_gap_at_an_edge() {
        let image = Size {
            width: 400.,
            height: 300.,
        };
        let zoomed = View {
            scale: 2.,
            x: -100.,
            y: -100.,
        };
        let by = |x, y| move_view(zoomed, image, STAGE, 1., Point::default(), Point { x, y });
        assert_eq!(
            by(30., -20.),
            View {
                scale: 2.,
                x: -70.,
                y: -120.
            }
        );
        // The image is 800 × 600 in a stage of 400 × 300: its left edge stops at 0, its right at 400.
        assert_eq!(
            by(500., 0.),
            View {
                scale: 2.,
                x: 0.,
                y: -100.
            }
        );
        assert_eq!(
            by(-1000., -1000.),
            View {
                scale: 2.,
                x: -400.,
                y: -300.
            }
        );
    }

    #[test]
    fn a_fitted_image_does_not_move_and_a_zoomed_one_does() {
        let image = Size {
            width: 800.,
            height: 600.,
        };
        let fitted = fit_view(image, STAGE);
        assert!(!movable(fitted, image, STAGE));
        let dragged = move_view(fitted, image, STAGE, 1., Point::default(), Point { x: 40., y: 40. });
        assert!(!changed(fitted, dragged));
        let zoomed = move_view(fitted, image, STAGE, 2., Point::default(), Point::default());
        assert!(movable(zoomed, image, STAGE));
        assert!(changed(fitted, zoomed));
    }

    #[test]
    fn a_notch_of_the_wheel_zooms_a_little_and_a_flick_at_most_twice() {
        let notch = wheel_factor(3. * WHEEL_LINE, false);
        assert!((notch - 1.149).abs() < 0.001, "{notch}");
        assert!((wheel_factor(-3. * WHEEL_LINE, false) * notch - 1.).abs() < 1e-5);
        assert_eq!(wheel_factor(10_000., false), 2.);
        assert_eq!(wheel_factor(-10_000., false), 0.5);
    }

    // As gasho-web's `wheelFactor` with ctrlKey, which a browser gives for a trackpad's pinch.
    #[test]
    fn with_ctrl_the_wheel_zooms_five_times_as_much_for_each_pixel() {
        assert!((wheel_factor(10., true) - wheel_factor(50., false)).abs() < 1e-6);
        assert_eq!(wheel_factor(100., true), 2.);
    }

    #[test]
    fn images_are_told_by_their_extension_but_an_svg_is_text() {
        assert!(is_previewed_image("a/b/photo.PNG"));
        assert!(is_previewed_image("shot.jpeg"));
        assert!(!is_previewed_image("logo.svg"));
        assert!(!is_previewed_image("png"));
        assert!(!is_previewed_image("notes.md"));
    }

    #[test]
    fn a_sent_image_opens_zoomed_and_an_svg_is_a_picture() {
        assert!(is_attached_image("shot.PNG"));
        assert!(is_attached_image("logo.svg"));
        assert!(!is_attached_image("notes.txt"));
        assert!(!is_attached_image("png"));
    }

    /// 完了の条件 5 of 4rtofl/Gasho.GPUI#695.
    #[cfg(feature = "canary")]
    #[test]
    fn gasho_canary_shows_an_ico_a_tiff_and_a_heic_as_images_and_goes_between_them() {
        let names = ["a.avif", "b.ICO", "c.tif", "d.TIFF", "e.heic", "f.HEIF"];
        let entries = names.map(|name| entry(name, "file"));
        let (paths, index) = folder_images("pics/d.TIFF", &entries);
        assert_eq!(paths, names.map(|name| format!("pics/{name}")));
        assert_eq!(index, Some(3));
        for name in names {
            assert!(is_attached_image(name), "{name}");
        }
        assert!(!is_previewed_image("a.tiff/notes"));
    }

    /// 完了の条件 8 of 4rtofl/Gasho.GPUI#695.
    #[cfg(not(feature = "canary"))]
    #[test]
    fn gasho_shows_an_ico_in_the_panel_alone_and_neither_a_tiff_nor_a_heic() {
        assert!(is_previewed_image("favicon.ico"));
        assert!(!is_attached_image("favicon.ico"));
        for name in ["b.ico", "c.tif", "d.tiff", "e.heic", "f.heif"] {
            assert_eq!(is_previewed_image(name), name == "b.ico", "{name}");
            assert!(!is_attached_image(name), "{name}");
        }
    }

    #[test]
    fn the_images_of_a_folder_are_its_image_files_in_the_listing_order() {
        let mut outside = entry("z.png", "file");
        outside.outside = true;
        let entries = [
            entry("b.png", "file"),
            entry("pics.png", "dir"),
            entry("notes.md", "file"),
            entry("a.jpg", "file"),
            entry("logo.svg", "file"),
            outside,
        ];
        let (paths, index) = folder_images("docs/a.jpg", &entries);
        assert_eq!(paths, ["docs/b.png", "docs/a.jpg"]);
        assert_eq!(index, Some(1));
        let (paths, index) = folder_images("b.png", &entries);
        assert_eq!(paths, ["b.png", "a.jpg"]);
        assert_eq!(index, Some(0));
        assert_eq!(folder_images("docs/gone.png", &entries).1, None);
    }

    #[test]
    fn the_arrows_go_to_the_neighbors_and_stop_at_the_ends() {
        let paths = ["a.png", "b.png", "c.png"].map(String::from);
        assert_eq!(step_image(&paths, 1, -1), Some("a.png"));
        assert_eq!(step_image(&paths, 1, 1), Some("c.png"));
        assert_eq!(step_image(&paths, 0, -1), None);
        assert_eq!(step_image(&paths, 2, 1), None);
        let one = ["a.png".to_owned()];
        assert_eq!(step_image(&one, 0, -1), None);
        assert_eq!(step_image(&one, 0, 1), None);
    }
}
