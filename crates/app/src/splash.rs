//! Startup splash screen for Tiya Download Manager (TDM): a sleek, frameless dark-navy and
//! electric-blue branding card shown briefly on interactive desktop launches (never on `/startup`,
//! `/fromhost`, `--cli`, `--headless`, or off-screen test runs), and openable via `/show splash`.

use std::time::{Duration, Instant};

use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Stroke, ViewportId, pos2, vec2};

const TITLE: &str = "Tiya Download Manager splash";
const W: f32 = 440.0;
const H: f32 = 232.0;
/// Auto-dismiss duration on normal startup.
const STARTUP_LIFETIME: Duration = Duration::from_millis(1200);
/// Longer duration when explicitly requested via `/show splash`.
const PREVIEW_LIFETIME: Duration = Duration::from_millis(3000);

pub struct Splash {
    born: Instant,
    lifetime: Duration,
    pos: Option<Pos2>,
    styled: bool,
}

impl Splash {
    /// Splash shown briefly on interactive startup.
    pub fn on_startup() -> Self {
        Self {
            born: Instant::now(),
            lifetime: STARTUP_LIFETIME,
            pos: None,
            styled: false,
        }
    }

    /// Splash opened via `/show splash`.
    pub fn preview() -> Self {
        Self {
            born: Instant::now(),
            lifetime: PREVIEW_LIFETIME,
            pos: None,
            styled: false,
        }
    }

    /// Show the splash viewport; returns `false` once dismissed or expired.
    pub fn show(&mut self, ctx: &egui::Context) -> bool {
        let elapsed = self.born.elapsed();
        if elapsed >= self.lifetime {
            return false;
        }
        if self.pos.is_none() {
            self.pos = center_position(ctx);
        }
        let mut builder = crate::chrome::popup_viewport(TITLE)
            .with_inner_size(vec2(W, H))
            .with_active(false)
            .with_always_on_top();
        if let Some(p) = self.pos {
            builder = builder.with_position(p);
        }

        let frac = (elapsed.as_secs_f32() / self.lifetime.as_secs_f32()).clamp(0.0, 1.0);
        // Smooth ease-out progress curve.
        let eased = 1.0 - (1.0 - frac).powi(3);
        let vid = ViewportId::from_hash_of("tdm-splash");
        let mut close_now = false;
        let mut just_styled = false;

        ctx.show_viewport_immediate(vid, builder, |ui, _| {
            if crate::chrome::style_popup(TITLE, crate::chrome::PopupLook::Floating) {
                just_styled = true;
            }
            crate::winui::name_window(ui, TITLE);
            let rc = ui.max_rect();
            let p = ui.painter();

            // Deep dark navy backdrop with subtle upper electric-blue glow band and crisp border.
            let navy_bg = Color32::from_rgb(0x08, 0x11, 0x24);
            let navy_card = Color32::from_rgb(0x0d, 0x19, 0x33);
            let electric = Color32::from_rgb(0x25, 0x89, 0xff);
            let cyan = Color32::from_rgb(0x38, 0xbd, 0xf8);
            let ice = Color32::from_rgb(0xf1, 0xf5, 0xf9);
            let slate = Color32::from_rgb(0x94, 0xa3, 0xb8);

            p.rect_filled(rc, CornerRadius::same(10), navy_bg);
            // Upper radial-feel accent strip
            let header_rc = Rect::from_min_max(rc.min, pos2(rc.right(), rc.top() + 132.0));
            p.rect_filled(header_rc, CornerRadius::same(10), navy_card);
            p.rect_stroke(
                rc.shrink(0.5),
                CornerRadius::same(10),
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(0x38, 0xbd, 0xf8, 120)),
                egui::StrokeKind::Inside,
            );

            // Top electric-blue accent rule
            p.rect_filled(
                Rect::from_min_size(pos2(rc.left() + 24.0, rc.top() + 1.0), vec2(W - 48.0, 2.0)),
                1.0,
                electric,
            );

            // App icon (128 px asset painted cleanly at 72x72)
            let icon_rc =
                Rect::from_min_size(pos2(rc.left() + 28.0, rc.top() + 34.0), vec2(72.0, 72.0));
            egui::Image::from_bytes(
                "bytes://tdm-128.png",
                include_bytes!("../assets/icons/app/tdm-128.png"),
            )
            .paint_at(ui, icon_rc);

            // Title + TDM badge + tagline
            let tx = rc.left() + 118.0;
            p.text(
                pos2(tx, rc.top() + 42.0),
                Align2::LEFT_TOP,
                "Tiya Download Manager",
                FontId::proportional(20.0),
                ice,
            );

            // TDM pill badge
            let badge_rc = Rect::from_min_size(pos2(tx, rc.top() + 72.0), vec2(44.0, 19.0));
            p.rect_filled(
                badge_rc,
                CornerRadius::same(4),
                Color32::from_rgba_unmultiplied(0x25, 0x89, 0xff, 45),
            );
            p.rect_stroke(
                badge_rc,
                CornerRadius::same(4),
                Stroke::new(1.0, cyan),
                egui::StrokeKind::Inside,
            );
            p.text(
                badge_rc.center(),
                Align2::CENTER_CENTER,
                "TDM",
                FontId::proportional(11.0),
                cyan,
            );

            p.text(
                pos2(tx + 54.0, rc.top() + 74.0),
                Align2::LEFT_TOP,
                format!("v{}", crate::help::VERSION),
                FontId::proportional(12.0),
                slate,
            );

            p.text(
                pos2(tx, rc.top() + 100.0),
                Align2::LEFT_TOP,
                crate::i18n::t("High-speed downloads, video & BitTorrent"),
                FontId::proportional(12.0),
                slate,
            );

            // Status line + modern electric-blue progress indicator
            p.text(
                pos2(rc.left() + 28.0, rc.bottom() - 62.0),
                Align2::LEFT_TOP,
                crate::i18n::t("Starting download engines…"),
                FontId::proportional(11.5),
                slate,
            );

            let bar_rc = Rect::from_min_size(
                pos2(rc.left() + 28.0, rc.bottom() - 40.0),
                vec2(W - 56.0, 8.0),
            );
            p.rect_filled(bar_rc, 4.0, Color32::from_rgb(0x16, 0x24, 0x42));
            let fill_w = (bar_rc.width() * eased).max(8.0).min(bar_rc.width());
            let fill_rc = Rect::from_min_size(bar_rc.min, vec2(fill_w, bar_rc.height()));
            crate::winui::fill_shaded(
                p,
                fill_rc,
                4.0,
                &[
                    (0.0, cyan),
                    (0.5, electric),
                    (1.0, Color32::from_rgb(0x16, 0x62, 0xd8)),
                ],
            );

            p.text(
                pos2(rc.right() - 28.0, rc.bottom() - 18.0),
                Align2::RIGHT_CENTER,
                "GPL-3.0-or-later",
                FontId::proportional(10.0),
                Color32::from_rgb(0x64, 0x74, 0x8b),
            );

            // Click or Escape dismisses immediately.
            let resp = ui.interact(rc, ui.scope_id().with("splash"), egui::Sense::click());
            if resp.clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                close_now = true;
            }
        });

        if just_styled {
            self.styled = true;
            crate::chrome::show_popup(ctx, vid);
        }
        ctx.request_repaint_after(Duration::from_millis(16));
        !close_now
    }
}

fn center_position(ctx: &egui::Context) -> Option<Pos2> {
    if let Some(rc) = ctx.input(|i| i.viewport().outer_rect) {
        return Some(pos2(
            (rc.center().x - W / 2.0).round(),
            (rc.center().y - H / 2.0).round(),
        ));
    }
    ctx.input(|i| i.viewport().monitor_size)
        .map(|m| pos2(((m.x - W) / 2.0).round(), ((m.y - H) / 2.0).round()))
}
