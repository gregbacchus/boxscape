//! Icon drawing (feature 010). The bundled SVG is rasterized as published; only the single-color
//! libraries are tinted, by resolving `currentColor`.

use resvg::usvg;
use tiny_skia::{Pixmap, PixmapPaint, Transform};

use super::{Canvas, area, number, px, word};
use crate::diag::{Diagnostic, code};
use crate::geom::result::IconGeometry;
use crate::model::theme::Style;

impl Canvas {
    pub(super) fn icon(&mut self, i: &IconGeometry, s: &Style) -> Result<(), Diagnostic> {
        // Validation has already reported an unknown name.
        let brand = self.brand.clone();
        let Ok(icon) = crate::icons::find_in(&i.name, brand.as_deref()) else {
            return Ok(());
        };
        let failed = || {
            Diagnostic::coded(
                code::RENDER_PNG_ENCODE,
                format!("The icon '{}' could not be drawn.", i.name),
            )
        };
        self.spend(area(i.r#box))?;
        let ink = word(s, "text.color", "#1f2937");
        let tinted = icon.svg.replace("currentColor", ink);
        let options = usvg::Options {
            // No icon may pull in anything from outside itself.
            image_href_resolver: usvg::ImageHrefResolver {
                resolve_data: Box::new(|_, _, _| None),
                resolve_string: Box::new(|_, _| None),
            },
            ..usvg::Options::default()
        };
        let tree = usvg::Tree::from_str(&tinted, &options).map_err(|_| failed())?;
        let side = px(i.r#box.w);
        let natural = tree.size();
        let scale = side / natural.width().max(natural.height());
        if !(scale > 0. && scale.is_finite()) {
            return Ok(());
        }
        // The area was spent above, so the side fits the raster limits.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let pixels = side.ceil() as u32;
        let mut layer = Pixmap::new(pixels, pixels).ok_or_else(failed)?;
        resvg::render(
            &tree,
            Transform::from_row(
                scale,
                0.,
                0.,
                scale,
                (side - natural.width() * scale) / 2.,
                (side - natural.height() * scale) / 2.,
            ),
            &mut layer.as_mut(),
        );
        self.image.draw_pixmap(
            0,
            0,
            layer.as_ref(),
            &PixmapPaint {
                opacity: number(s, "opacity", 1.),
                ..PixmapPaint::default()
            },
            self.transform.pre_translate(px(i.r#box.x), px(i.r#box.y)),
            self.clip.as_ref(),
        );
        Ok(())
    }
}
