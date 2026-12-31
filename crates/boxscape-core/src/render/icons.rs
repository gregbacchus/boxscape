//! Icon drawing (feature 010). The bundled SVG is rasterized as published; only the single-color
//! libraries are tinted, by resolving `currentColor`.

use resvg::usvg;
use tiny_skia::{Pixmap, PixmapPaint, Transform};

use super::{Canvas, area, number, px, word};
use crate::diag::{Diagnostic, code};
use crate::geom::result::{IconGeometry, Rect};
use crate::model::svg::{Svg, SvgFit};
use crate::model::theme::Style;
use crate::value::Num;

/// Parses SVG that may not pull in anything from outside itself.
fn parse(text: &str) -> Option<usvg::Tree> {
    let options = usvg::Options {
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _| None),
            resolve_string: Box::new(|_, _| None),
        },
        ..usvg::Options::default()
    };
    usvg::Tree::from_str(text, &options).ok()
}

impl Canvas {
    /// Draws custom art, which validation has accepted, into the box of its element.
    pub(super) fn art(
        &mut self,
        svg: &Svg,
        text: &str,
        r: Rect,
        s: &Style,
    ) -> Result<(), Diagnostic> {
        let failed =
            || Diagnostic::coded(code::RENDER_PNG_ENCODE, "A custom SVG could not be drawn.");
        let Ok(art) = crate::svg::inspect(text) else {
            return Ok(());
        };
        // Art is drawn shape by shape, so its cost grows with both.
        let shapes = u64::try_from(art.normalized.matches('<').count()).unwrap_or(u64::MAX);
        // Each `<use>` may draw everything again.
        let uses = art.normalized.matches("<use").count();
        let repeats = u64::try_from(uses).unwrap_or(u64::MAX).saturating_add(1);
        let cost = area(r).saturating_mul(1 + shapes / 64);
        self.spend(cost.saturating_mul(repeats))?;
        let tree = parse(&art.normalized).ok_or_else(failed)?;
        let placed = crate::svg::place(
            art.view,
            [r.x, r.y, r.w, r.h].map(Num::thousandths),
            svg.fit == SvgFit::Stretch,
        );
        let [x, y, w, h] = placed.area.map(|v| px(Num::from_thousandths(v)));
        let size = tree.size();
        let transform = Transform::from_scale(w / size.width(), h / size.height());
        self.paint(&tree, transform, [x, y], [w, h], s)
            .ok_or_else(failed)
    }

    /// Rasterizes `tree` on a layer of its own and puts it at `at`.
    fn paint(
        &mut self,
        tree: &usvg::Tree,
        transform: Transform,
        at: [f32; 2],
        size: [f32; 2],
        s: &Style,
    ) -> Option<()> {
        if !(size[0] >= 0.5 && size[1] >= 0.5) {
            return Some(());
        }
        // The area was spent by the caller, so the sides fit the raster limits.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let [w, h] = size.map(|v| v.ceil() as u32);
        let mut layer = Pixmap::new(w, h)?;
        resvg::render(tree, transform, &mut layer.as_mut());
        self.image.draw_pixmap(
            0,
            0,
            layer.as_ref(),
            &PixmapPaint {
                opacity: number(s, "opacity", 1.),
                ..PixmapPaint::default()
            },
            self.transform.pre_translate(at[0], at[1]),
            self.clip.as_ref(),
        );
        Some(())
    }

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
        let tree = parse(&tinted).ok_or_else(failed)?;
        let natural = tree.size();
        let side = px(i.r#box.w);
        let scale = side / natural.width().max(natural.height());
        let transform = Transform::from_row(
            scale,
            0.,
            0.,
            scale,
            (side - natural.width() * scale) / 2.,
            (side - natural.height() * scale) / 2.,
        );
        let at = [px(i.r#box.x), px(i.r#box.y)];
        self.paint(&tree, transform, at, [side, side], s)
            .ok_or_else(failed)?;
        Ok(())
    }
}
