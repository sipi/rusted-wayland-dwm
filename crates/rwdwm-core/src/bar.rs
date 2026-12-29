//! La barre d'état : modèle déclaratif, découpage en zones, dessin, clics.
//!
//! Transposition de `drawbar()` et de la partie « barre » de `buttonpress()`
//! de dwm. Le découpage en zones ([`segments`]) est partagé par le dessin
//! ([`draw`]) et le test de clic ([`click_at`]).
//!
//! La barre avancée ajoute des **widgets** (battement, horloge, CPU, RAM,
//! systray, power, config…) dont les types sont dans le sous-module
//! [`widgets`]. Ces widgets sont déclaratifs : le noyau stocke leur état,
//! le compositeur fournit les valeurs, [`draw`] rend l'image.
//!
//! Toutes les coordonnées sont en pixels logiques, relatives au coin supérieur
//! gauche de la barre.

pub mod widgets;

use crate::config::{Colors, Scheme};
use crate::font::{self, FONT_H, FONT_W};
use widgets::{Widget, WidgetKind, WidgetValue, SYSTRAY_ICON_W};

/// Hauteur de la barre : hauteur de police + 2 (`bh` de dwm).
pub const BAR_HEIGHT: i32 = FONT_H + 2;
/// Marge horizontale totale d'un texte (`lrpad` de dwm).
pub const LRPAD: i32 = FONT_H;
/// Décalage de l'indicateur d'occupation (`boxs` de dwm).
pub const BOX_OFFSET: i32 = FONT_H / 9;
/// Côté de l'indicateur d'occupation (`boxw` de dwm).
pub const BOX_SIZE: i32 = FONT_H / 6 + 2;
/// Hauteur de la barre de progression des widgets (batterie, CPU, RAM).
pub const PROGRESS_H: i32 = BOX_SIZE;
/// Largeur de la barre de progression (marge gauche du widget de pourcentage).
pub const PROGRESS_PAD: i32 = FONT_H;

/// État d'un tag dans la barre.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagView {
    /// Nom du tag.
    pub label: String,
    /// Le tag fait partie du tagset affiché.
    pub selected: bool,
    /// Au moins un client porte ce tag.
    pub occupied: bool,
    /// Un client urgent porte ce tag.
    pub urgent: bool,
    /// Le client sélectionné (du moniteur sélectionné) porte ce tag.
    pub filled: bool,
}

/// Contenu d'une barre. Deux vues égales produisent le même dessin : le
/// compositeur ne redessine que lorsque la vue change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarView {
    /// Les tags, dans l'ordre.
    pub tags: Vec<TagView>,
    /// Symbole de la disposition courante.
    pub layout_symbol: String,
    /// Titre du client sélectionné du moniteur.
    pub title: Option<String>,
    /// Le client sélectionné est flottant.
    pub title_floating: bool,
    /// Le client sélectionné est de taille fixe.
    pub title_fixed: bool,
    /// La barre est celle du moniteur sélectionné.
    pub is_selected_monitor: bool,
    /// Texte de statut (moniteur sélectionné uniquement).
    pub status: Option<String>,
    /// Widgets de la barre avancée, dans l'ordre, à droite du statut.
    pub widgets: Vec<Widget>,
}

/// Nature d'une zone de la barre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentKind {
    /// Le tag d'indice donné.
    Tag(usize),
    /// Le symbole de disposition.
    LayoutSymbol,
    /// Le titre de la fenêtre.
    Title,
    /// Le texte de statut.
    Status,
    /// Le widget d'indice donné.
    Widget(usize),
}

/// Zone horizontale de la barre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    /// Nature.
    pub kind: SegmentKind,
    /// Abscisse de début.
    pub x: i32,
    /// Largeur.
    pub w: i32,
}

/// Cible d'un clic sur la barre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarClick {
    /// Le tag d'indice donné.
    Tag(usize),
    /// Le symbole de disposition.
    LayoutSymbol,
    /// Le titre de la fenêtre.
    Title,
    /// Le texte de statut.
    Status,
    /// Le widget d'indice donné.
    Widget(usize),
}

/// Largeur d'un widget, en pixels logiques.
///
/// Les widgets textuels prennent la place de leur texte ; le systray prend
/// une place fixe par icône. Les widgets de pourcentage (batterie, CPU, RAM)
/// réservent en plus une barre de progression de largeur [`PROGRESS_PAD`].
/// La largeur correspond au rendu de [`draw`] : ni trou, ni débordement.
pub fn widget_width(widget: &Widget) -> i32 {
    match &widget.value {
        WidgetValue::Systray(n) => (*n as i32).max(0) * SYSTRAY_ICON_W,
        WidgetValue::Battery { .. } | WidgetValue::CpuUsage(_) | WidgetValue::RamUsage(_) => {
            textw(&widget_text(widget)) + PROGRESS_PAD
        }
        _ => textw(&widget_text(widget)),
    }
}

/// Largeur totale de la zone des widgets.
pub fn widgets_width(widgets: &[Widget]) -> i32 {
    widgets.iter().map(widget_width).sum()
}

/// Texte affiché d'un widget (pour le dessin et les tests).
pub fn widget_text(widget: &Widget) -> String {
    match &widget.value {
        WidgetValue::Battery { percent, charging } => {
            let mark = if *charging { '+' } else { ' ' };
            format!("{percent:3}{mark}")
        }
        WidgetValue::Time(s) => s.clone(),
        WidgetValue::CpuUsage(p) => format!("{p:3}%"),
        WidgetValue::RamUsage(p) => format!("{p:3}%"),
        WidgetValue::Systray(_) => String::new(),
        WidgetValue::Power => "PWR".into(),
        WidgetValue::Config => "CFG".into(),
        WidgetValue::Tool(s) => s.clone(),
    }
}

/// Largeur d'un texte avec ses marges (`TEXTW` de dwm).
pub fn textw(s: &str) -> i32 {
    font::text_width(s) + LRPAD
}

/// Largeur de la zone de statut : texte + 2 px de marge droite.
fn status_width(view: &BarView) -> i32 {
    view.status.as_deref().map_or(0, |s| font::text_width(s) + 2)
}

/// Découpe une barre de largeur `width` en zones, de gauche à droite.
///
/// L'ordre est : tags, symbole de disposition, titre, statut, widgets. Les
/// widgets (barre avancée) sont prioritaires à droite : si la barre est
/// trop étroite, c'est le titre qui disparaît d'abord, comme dans dwm.
pub fn segments(view: &BarView, width: i32) -> Vec<Segment> {
    let mut out = Vec::with_capacity(view.tags.len() + 3 + view.widgets.len());
    let mut x = 0;
    for (i, tag) in view.tags.iter().enumerate() {
        let w = textw(&tag.label);
        out.push(Segment { kind: SegmentKind::Tag(i), x, w });
        x += w;
    }
    let w = textw(&view.layout_symbol);
    out.push(Segment { kind: SegmentKind::LayoutSymbol, x, w });
    x += w;
    // Widgets à droite : largeur totale fixe, prioritaire sur le titre.
    let widgets_w = widgets_width(&view.widgets).min((width - x).max(0));
    let tw = status_width(view).min((width - x - widgets_w).max(0));
    let title_w = width - tw - widgets_w - x;
    if title_w > BAR_HEIGHT {
        out.push(Segment { kind: SegmentKind::Title, x, w: title_w });
    }
    if tw > 0 {
        out.push(Segment { kind: SegmentKind::Status, x: width - widgets_w - tw, w: tw });
    }
    // Les widgets sont les zones les plus à droite.
    let mut wx = width - widgets_w;
    for (i, widget) in view.widgets.iter().enumerate() {
        let w = widget_width(widget);
        out.push(Segment { kind: SegmentKind::Widget(i), x: wx, w });
        wx += w;
    }
    out
}

/// Zone de la barre située à l'abscisse `x` (`buttonpress` de dwm).
pub fn click_at(view: &BarView, width: i32, x: i32) -> BarClick {
    let mut end = 0;
    for (i, tag) in view.tags.iter().enumerate() {
        end += textw(&tag.label);
        if x < end {
            return BarClick::Tag(i);
        }
    }
    if x < end + textw(&view.layout_symbol) {
        BarClick::LayoutSymbol
    } else {
        // Les widgets sont les zones les plus à droite.
        let widgets_w = widgets_width(&view.widgets).min((width - end - textw(&view.layout_symbol)).max(0));
        let widget_x = width - widgets_w;
        if widgets_w > 0 && x >= widget_x {
            let mut wx = widget_x;
            for (i, widget) in view.widgets.iter().enumerate() {
                let w = widget_width(widget);
                if x >= wx && x < wx + w {
                    return BarClick::Widget(i);
                }
                wx += w;
            }
        }
        if view.status.is_some() && x >= width - widgets_w - status_width(view) {
            BarClick::Status
        } else {
            BarClick::Title
        }
    }
}

/// Image de la barre, en ARGB8888 (octets `B, G, R, A`), lignes de haut en bas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarPixmap {
    /// Largeur en pixels physiques.
    pub width: i32,
    /// Hauteur en pixels physiques.
    pub height: i32,
    /// `width * height * 4` octets.
    pub data: Vec<u8>,
}

impl BarPixmap {
    /// Couleur `0xAARRGGBB` du pixel `(x, y)`.
    pub fn pixel(&self, x: i32, y: i32) -> u32 {
        let o = ((y * self.width + x) * 4) as usize;
        u32::from_le_bytes([self.data[o], self.data[o + 1], self.data[o + 2], self.data[o + 3]])
    }
}

/// Surface de dessin en pixels logiques.
struct Canvas {
    w: i32,
    h: i32,
    px: Vec<u32>,
}

impl Canvas {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        for yy in y.max(0)..(y + h).min(self.h) {
            let row = (yy * self.w) as usize;
            for xx in x.max(0)..(x + w).min(self.w) {
                self.px[row + xx as usize] = color;
            }
        }
    }

    fn outline(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        self.rect(x, y, w, 1, color);
        self.rect(x, y + h - 1, w, 1, color);
        self.rect(x, y, 1, h, color);
        self.rect(x + w - 1, y, 1, h, color);
    }

    /// `drw_rect` de dwm : carré plein ou contour.
    fn indicator(&mut self, x: i32, filled: bool, color: u32) {
        if filled {
            self.rect(x + BOX_OFFSET, BOX_OFFSET, BOX_SIZE, BOX_SIZE, color);
        } else {
            self.outline(x + BOX_OFFSET, BOX_OFFSET, BOX_SIZE, BOX_SIZE, color);
        }
    }

    /// Barre de progression horizontale : fond, puis portion de `fraction`
    /// (coercée entre 0 et 1) en couleur `fg`.
    ///
    /// Utilisée par les widgets de pourcentage (batterie, CPU, RAM). La barre
    /// est dessinée sur une bande verticale centrée de hauteur [`PROGRESS_H`].
    fn progress_bar(&mut self, x: i32, y: i32, w: i32, fraction: f64, fg: u32, bg: u32) {
        let frac = fraction.clamp(0.0, 1.0);
        self.rect(x, y, w.max(0), PROGRESS_H, bg);
        let filled = (w as f64 * frac).round() as i32;
        if filled > 0 {
            self.rect(x, y, filled, PROGRESS_H, fg);
        }
    }

    /// Pictogramme générique du systray : un carré creux centré, d'un côté
    /// donné (icône de la couche de barre en v0.1).
    fn box_icon(&mut self, x: i32, y: i32, size: i32, fg: u32, bg: u32) {
        self.rect(x, y, size, size, bg);
        self.outline(x, y, size, size, fg);
    }

    fn glyph(&mut self, x: i32, y: i32, c: char, color: u32) {
        for (row, bits) in font::glyph(c).iter().enumerate() {
            let yy = y + row as i32;
            if yy < 0 || yy >= self.h {
                continue;
            }
            for col in 0..FONT_W {
                let xx = x + col;
                if bits & (0x80 >> col) != 0 && xx >= 0 && xx < self.w {
                    self.px[(yy * self.w + xx) as usize] = color;
                }
            }
        }
    }

    /// `drw_text` de dwm : fond, puis texte décalé de `lpad`, tronqué avec
    /// `...` s'il dépasse la zone `[x, x + w)`.
    fn text(&mut self, x: i32, w: i32, lpad: i32, text: &str, fg: u32, bg: u32) {
        self.rect(x, 0, w, self.h, bg);
        let max_chars = ((w - lpad).max(0) / FONT_W) as usize;
        let count = text.chars().count();
        let (shown, ellipsis) = if count <= max_chars {
            (count, 0)
        } else if max_chars > 3 {
            (max_chars - 3, 3)
        } else {
            (max_chars, 0)
        };
        let y = (self.h - FONT_H) / 2;
        let mut cx = x + lpad;
        for c in text.chars().take(shown).chain(std::iter::repeat_n('.', ellipsis)) {
            self.glyph(cx, y, c, fg);
            cx += FONT_W;
        }
    }
}

/// Dessine la barre.
///
/// - `width` : largeur logique ;
/// - `scale` : facteur d'échelle entier (l'image fait `width * scale` pixels
///   de large et `BAR_HEIGHT * scale` de haut).
pub fn draw(view: &BarView, width: i32, scale: i32, colors: &Colors) -> BarPixmap {
    let width = width.max(1);
    let scale = scale.max(1);
    let Colors { norm, sel, .. } = *colors;
    let mut cv = Canvas { w: width, h: BAR_HEIGHT, px: vec![norm.bg.argb(); (width * BAR_HEIGHT) as usize] };

    // Le statut est dessiné en premier : sur une barre trop étroite, les tags
    // le recouvrent (comportement de dwm).
    for seg in segments(view, width).iter().rev() {
        match seg.kind {
            SegmentKind::Status => {
                let s = view.status.as_deref().unwrap_or("");
                cv.text(seg.x, seg.w, 0, s, norm.fg.argb(), norm.bg.argb());
            }
            SegmentKind::Tag(i) => {
                let tag = &view.tags[i];
                let scheme = if tag.selected { sel } else { norm };
                let (fg, bg) = fg_bg(scheme, tag.urgent);
                cv.text(seg.x, seg.w, LRPAD / 2, &tag.label, fg, bg);
                if tag.occupied {
                    cv.indicator(seg.x, tag.filled, fg);
                }
            }
            SegmentKind::LayoutSymbol => {
                cv.text(seg.x, seg.w, LRPAD / 2, &view.layout_symbol, norm.fg.argb(), norm.bg.argb());
            }
            SegmentKind::Title => match &view.title {
                Some(title) => {
                    let scheme = if view.is_selected_monitor { sel } else { norm };
                    let (fg, bg) = fg_bg(scheme, false);
                    cv.text(seg.x, seg.w, LRPAD / 2, title, fg, bg);
                    if view.title_floating {
                        cv.indicator(seg.x, view.title_fixed, fg);
                    }
                }
                None => cv.rect(seg.x, 0, seg.w, BAR_HEIGHT, norm.bg.argb()),
            },
            SegmentKind::Widget(i) => {
                let widget = &view.widgets[i];
                // Les widgets interactifs (power, config, tool) s'affichent
                // sur le schéma de sélection ; les autres sur le schéma normal.
                let (fg, bg) = if widget.is_clickable() { fg_bg(sel, false) } else { fg_bg(norm, false) };
                match &widget.value {
                    // Widgets de pourcentage : barre de progression à gauche,
                    // texte à droite.
                    WidgetValue::Battery { percent, .. }
                    | WidgetValue::CpuUsage(percent)
                    | WidgetValue::RamUsage(percent) => {
                        let tw = textw(&widget_text(widget));
                        let bar_w = (seg.w - tw).max(0);
                        let frac = (*percent as f64) / 100.0;
                        let y = (BAR_HEIGHT - PROGRESS_H) / 2;
                        cv.progress_bar(seg.x, y, bar_w, frac, fg, bg);
                        cv.text(seg.x + bar_w, seg.w - bar_w, 0, &widget_text(widget), fg, bg);
                    }
                    // Systray : une série de pictogrammes.
                    WidgetValue::Systray(n) => {
                        let size = BOX_SIZE;
                        let y = (BAR_HEIGHT - size) / 2;
                        for k in 0..*n {
                            let ix = seg.x + k as i32 * SYSTRAY_ICON_W + (SYSTRAY_ICON_W - size) / 2;
                            cv.box_icon(ix, y, size, fg, bg);
                        }
                    }
                    // Widgets textuels simples.
                    _ => cv.text(seg.x, seg.w, 0, &widget_text(widget), fg, bg),
                }
            }
        }
    }

    let (pw, ph) = (width * scale, BAR_HEIGHT * scale);
    let mut data = Vec::with_capacity((pw * ph * 4) as usize);
    for y in 0..ph {
        let row = ((y / scale) * width) as usize;
        for x in 0..pw {
            data.extend_from_slice(&cv.px[row + (x / scale) as usize].to_le_bytes());
        }
    }
    BarPixmap { width: pw, height: ph, data }
}

/// Couleurs de texte et de fond d'un jeu, éventuellement inversées (urgence).
fn fg_bg(scheme: Scheme, invert: bool) -> (u32, u32) {
    if invert {
        (scheme.bg.argb(), scheme.fg.argb())
    } else {
        (scheme.fg.argb(), scheme.bg.argb())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    fn view() -> BarView {
        BarView {
            tags: (1..=9)
                .map(|i| TagView {
                    label: i.to_string(),
                    selected: i == 1,
                    occupied: false,
                    urgent: false,
                    filled: false,
                })
                .collect(),
            layout_symbol: "[]=".into(),
            title: Some("foot".into()),
            title_floating: false,
            title_fixed: false,
            is_selected_monitor: true,
            status: Some("rwdwm-0.1.0".into()),
            widgets: Vec::new(),
        }
    }

    const NORM_BG: u32 = 0xff222222;
    const NORM_FG: u32 = 0xffbbbbbb;
    const SEL_BG: u32 = 0xff005577;
    const SEL_FG: u32 = 0xffeeeeee;

    fn count(p: &BarPixmap, x0: i32, x1: i32, color: u32) -> usize {
        (0..p.height).flat_map(|y| (x0..x1).map(move |x| (x, y))).filter(|&(x, y)| p.pixel(x, y) == color).count()
    }

    #[test]
    fn dwm_metrics() {
        assert_eq!(BAR_HEIGHT, 18);
        assert_eq!(LRPAD, 16);
        assert_eq!((BOX_OFFSET, BOX_SIZE), (1, 4));
        assert_eq!(textw("1"), 24);
        assert_eq!(textw("[]="), 40);
    }

    #[test]
    fn segments_layout() {
        let segs = segments(&view(), 1280);
        assert_eq!(segs.len(), 12);
        assert_eq!(segs[0], Segment { kind: SegmentKind::Tag(0), x: 0, w: 24 });
        assert_eq!(segs[8], Segment { kind: SegmentKind::Tag(8), x: 192, w: 24 });
        assert_eq!(segs[9], Segment { kind: SegmentKind::LayoutSymbol, x: 216, w: 40 });
        // statut : 11 caractères × 8 + 2
        assert_eq!(segs[11], Segment { kind: SegmentKind::Status, x: 1280 - 90, w: 90 });
        assert_eq!(segs[10], Segment { kind: SegmentKind::Title, x: 256, w: 1280 - 90 - 256 });
        // Les zones pavent exactement la barre.
        assert_eq!(segs.iter().map(|s| s.w).sum::<i32>(), 1280);
    }

    #[test]
    fn no_status_on_unselected_monitor() {
        let mut v = view();
        v.status = None;
        let segs = segments(&v, 800);
        assert!(segs.iter().all(|s| s.kind != SegmentKind::Status));
        assert_eq!(segs.last().unwrap(), &Segment { kind: SegmentKind::Title, x: 256, w: 544 });
    }

    #[test]
    fn narrow_bar_drops_title() {
        let segs = segments(&view(), 300);
        assert!(segs.iter().all(|s| s.kind != SegmentKind::Title));
        let status = segs.iter().find(|s| s.kind == SegmentKind::Status).unwrap();
        assert_eq!((status.x, status.w), (256, 44));
    }

    #[test]
    fn clicks() {
        let v = view();
        assert_eq!(click_at(&v, 1280, 0), BarClick::Tag(0));
        assert_eq!(click_at(&v, 1280, 23), BarClick::Tag(0));
        assert_eq!(click_at(&v, 1280, 24), BarClick::Tag(1));
        assert_eq!(click_at(&v, 1280, 215), BarClick::Tag(8));
        assert_eq!(click_at(&v, 1280, 216), BarClick::LayoutSymbol);
        assert_eq!(click_at(&v, 1280, 255), BarClick::LayoutSymbol);
        assert_eq!(click_at(&v, 1280, 256), BarClick::Title);
        assert_eq!(click_at(&v, 1280, 1189), BarClick::Title);
        assert_eq!(click_at(&v, 1280, 1190), BarClick::Status);
        assert_eq!(click_at(&v, 1280, 1279), BarClick::Status);
    }

    #[test]
    fn clicks_agree_with_segments() {
        let v = view();
        for seg in segments(&v, 1000) {
            let expected = match seg.kind {
                SegmentKind::Tag(i) => BarClick::Tag(i),
                SegmentKind::LayoutSymbol => BarClick::LayoutSymbol,
                SegmentKind::Title => BarClick::Title,
                SegmentKind::Status => BarClick::Status,
                SegmentKind::Widget(i) => BarClick::Widget(i),
            };
            assert_eq!(click_at(&v, 1000, seg.x), expected);
            assert_eq!(click_at(&v, 1000, seg.x + seg.w - 1), expected);
        }
    }

    #[test]
    fn draw_uses_dwm_colors() {
        let colors = Config::default().colors;
        let p = draw(&view(), 1280, 1, &colors);
        assert_eq!((p.width, p.height), (1280, 18));
        assert_eq!(p.data.len(), 1280 * 18 * 4);
        // Tag 1 sélectionné : fond cyan, texte clair.
        assert_eq!(p.pixel(0, 0), SEL_BG);
        assert!(count(&p, 0, 24, SEL_FG) > 0);
        assert_eq!(count(&p, 0, 24, NORM_BG), 0);
        // Tag 2 non sélectionné : fond gris, texte gris clair.
        assert_eq!(p.pixel(24, 0), NORM_BG);
        assert!(count(&p, 24, 48, NORM_FG) > 0);
        // Titre du moniteur sélectionné : fond cyan.
        assert_eq!(p.pixel(256, 0), SEL_BG);
        assert_eq!(p.pixel(1189, 17), SEL_BG);
        // Statut : schéma normal.
        assert_eq!(p.pixel(1190, 0), NORM_BG);
        assert!(count(&p, 1190, 1280, NORM_FG) > 0);
    }

    #[test]
    fn occupied_indicator_outline_and_filled() {
        let colors = Config::default().colors;
        let mut v = view();
        v.tags[1].occupied = true;
        let p = draw(&v, 1280, 1, &colors);
        // Contour 4×4 en (25..29, 1..5) : coins allumés, centre éteint.
        assert_eq!(p.pixel(25, 1), NORM_FG);
        assert_eq!(p.pixel(28, 4), NORM_FG);
        assert_eq!(p.pixel(26, 2), NORM_BG);
        v.tags[1].filled = true;
        let p = draw(&v, 1280, 1, &colors);
        assert_eq!(p.pixel(26, 2), NORM_FG);
        // Tag non occupé : pas d'indicateur.
        assert_eq!(p.pixel(49, 1), NORM_BG);
    }

    #[test]
    fn urgent_tag_is_inverted() {
        let colors = Config::default().colors;
        let mut v = view();
        v.tags[2].urgent = true;
        let p = draw(&v, 1280, 1, &colors);
        assert_eq!(p.pixel(48, 0), NORM_FG);
        assert!(count(&p, 48, 72, NORM_BG) > 0);
    }

    #[test]
    fn title_scheme_and_floating_marker() {
        let colors = Config::default().colors;
        let mut v = view();
        v.is_selected_monitor = false;
        v.status = None;
        let p = draw(&v, 800, 1, &colors);
        assert_eq!(p.pixel(256, 0), NORM_BG);
        v.is_selected_monitor = true;
        v.title_floating = true;
        let p = draw(&v, 800, 1, &colors);
        assert_eq!(p.pixel(257, 1), SEL_FG);
        assert_eq!(p.pixel(258, 2), SEL_BG);
        v.title_fixed = true;
        assert_eq!(draw(&v, 800, 1, &colors).pixel(258, 2), SEL_FG);
        v.title = None;
        assert_eq!(draw(&v, 800, 1, &colors).pixel(256, 0), NORM_BG);
    }

    #[test]
    fn long_title_is_truncated_with_ellipsis() {
        let colors = Config::default().colors;
        let mut v = view();
        v.status = None;
        v.title = Some("x".repeat(500));
        let long = draw(&v, 400, 1, &colors);
        // Zone de titre : 256..400, soit 144 px ; texte à partir de 264 :
        // 17 caractères dont les 3 derniers sont des points.
        v.title = Some(format!("{}...", "x".repeat(14)));
        assert_eq!(long, draw(&v, 400, 1, &colors));
        // Rien n'est dessiné au-delà du dernier caractère.
        assert_eq!(count(&long, 264 + 17 * 8, 400, SEL_FG), 0);
    }

    #[test]
    fn scale_doubles_pixels() {
        let colors = Config::default().colors;
        let p1 = draw(&view(), 300, 1, &colors);
        let p2 = draw(&view(), 300, 2, &colors);
        assert_eq!((p2.width, p2.height), (600, 36));
        for y in 0..18 {
            for x in 0..300 {
                let c = p1.pixel(x, y);
                assert_eq!(p2.pixel(2 * x, 2 * y), c);
                assert_eq!(p2.pixel(2 * x + 1, 2 * y + 1), c);
            }
        }
    }

    #[test]
    fn unknown_glyphs_do_not_panic() {
        let colors = Config::default().colors;
        let mut v = view();
        v.title = Some("日本語 😀 été".into());
        let p = draw(&v, 600, 1, &colors);
        assert!(count(&p, 256, 500, SEL_FG) > 0);
    }

    #[test]
    fn degenerate_widths_do_not_panic() {
        let colors = Config::default().colors;
        for w in [0, 1, 7, 17, 100] {
            let p = draw(&view(), w, 1, &colors);
            assert_eq!(p.width, w.max(1));
        }
    }

    // --------------------------------------------------------------- widgets

    fn widget(kind: WidgetKind, value: WidgetValue) -> Widget {
        Widget::new(kind, value)
    }

    #[test]
    fn widget_widths() {
        assert_eq!(widget_width(&widget(WidgetKind::Time, WidgetValue::Time("12:00".into()))), textw("12:00"));
        // Les widgets de pourcentage réservent une barre de progression.
        assert_eq!(widget_width(&widget(WidgetKind::CpuUsage, WidgetValue::CpuUsage(42))), textw(" 42%") + PROGRESS_PAD);
        assert_eq!(widget_width(&widget(WidgetKind::RamUsage, WidgetValue::RamUsage(7))), textw("  7%") + PROGRESS_PAD);
        assert_eq!(widget_width(&widget(WidgetKind::Battery, WidgetValue::Battery { percent: 80, charging: false })), textw(" 80 ") + PROGRESS_PAD);
        assert_eq!(widget_width(&widget(WidgetKind::Power, WidgetValue::Power)), textw("PWR"));
        assert_eq!(widget_width(&widget(WidgetKind::Config, WidgetValue::Config)), textw("CFG"));
        // Systray : une largeur fixe par icône.
        assert_eq!(widget_width(&widget(WidgetKind::Systray, WidgetValue::Systray(3))), 3 * SYSTRAY_ICON_W);
        assert_eq!(widget_width(&widget(WidgetKind::Systray, WidgetValue::Systray(0))), 0);
    }

    #[test]
    fn widget_texts() {
        assert_eq!(widget_text(&widget(WidgetKind::Battery, WidgetValue::Battery { percent: 80, charging: false })), " 80 ");
        assert_eq!(widget_text(&widget(WidgetKind::Battery, WidgetValue::Battery { percent: 80, charging: true })), " 80+");
        assert_eq!(widget_text(&widget(WidgetKind::Time, WidgetValue::Time("12:00".into()))), "12:00");
        assert_eq!(widget_text(&widget(WidgetKind::CpuUsage, WidgetValue::CpuUsage(42))), " 42%");
        assert_eq!(widget_text(&widget(WidgetKind::Power, WidgetValue::Power)), "PWR");
    }

    #[test]
    fn widgets_sit_to_the_right_of_the_status() {
        let mut v = view();
        v.widgets = vec![
            widget(WidgetKind::Time, WidgetValue::Time("12:00".into())),
            widget(WidgetKind::Power, WidgetValue::Power),
        ];
        let segs = segments(&v, 1280);
        let widget_segs: Vec<_> = segs.iter().filter(|s| matches!(s.kind, SegmentKind::Widget(_))).collect();
        assert_eq!(widget_segs.len(), 2);
        // Les widgets sont les zones les plus à droite.
        assert_eq!(widget_segs[0].x + widget_segs[0].w + widget_segs[1].w, 1280);
        // Le statut est juste à gauche des widgets.
        let status = segs.iter().find(|s| s.kind == SegmentKind::Status).unwrap();
        assert_eq!(status.x + status.w, widget_segs[0].x);
    }

    #[test]
    fn click_on_widgets() {
        let mut v = view();
        v.widgets = vec![
            widget(WidgetKind::Time, WidgetValue::Time("12:00".into())),
            widget(WidgetKind::Power, WidgetValue::Power),
        ];
        let w0 = widget_width(&v.widgets[0]);
        // Le widget 0 occupe [1280 - widgets_width, 1280 - widgets_width + w0),
        // le widget 1 commence à 1280 - widgets_width + w0.
        assert_eq!(click_at(&v, 1280, 1280 - widgets_width(&v.widgets)), BarClick::Widget(0));
        assert_eq!(click_at(&v, 1280, 1280 - widgets_width(&v.widgets) + w0 - 1), BarClick::Widget(0));
        assert_eq!(click_at(&v, 1280, 1280 - widgets_width(&v.widgets) + w0), BarClick::Widget(1));
        assert_eq!(click_at(&v, 1280, 1280 - 1), BarClick::Widget(1));
        // À gauche des widgets : le statut.
        assert_eq!(click_at(&v, 1280, 1280 - widgets_width(&v.widgets) - 1), BarClick::Status);
    }

    #[test]
    fn widgets_do_not_panic_when_wide() {
        let colors = Config::default().colors;
        let mut v = view();
        v.widgets = vec![
            widget(WidgetKind::Time, WidgetValue::Time("12:00".into())),
            widget(WidgetKind::CpuUsage, WidgetValue::CpuUsage(100)),
            widget(WidgetKind::RamUsage, WidgetValue::RamUsage(50)),
        ];
        let p = draw(&v, 400, 1, &colors);
        assert_eq!(p.width, 400);
    }

    // --------------------------------------------- rendu des widgets (8.2)

    fn widget_segment(v: &BarView, width: i32) -> Segment {
        segments(v, width)
            .into_iter()
            .find(|s| matches!(s.kind, SegmentKind::Widget(_)))
            .expect("un widget est présent")
    }

    #[test]
    fn cpu_progress_bar_fills_by_value() {
        let colors = Config::default().colors;
        let mut v = view();
        v.widgets = vec![widget(WidgetKind::CpuUsage, WidgetValue::CpuUsage(100))];
        let seg = widget_segment(&v, 1280);
        let y = (BAR_HEIGHT - PROGRESS_H) / 2;
        // Barre pleine à 100 % : toute la largeur de la barre est en fg.
        let p = draw(&v, 1280, 1, &colors);
        assert_eq!(p.pixel(seg.x, y + 1), NORM_FG);
        assert_eq!(p.pixel(seg.x + PROGRESS_PAD - 1, y + 1), NORM_FG);
        // Le texte est dessiné à droite de la barre.
        assert!(count(&p, seg.x + PROGRESS_PAD, seg.x + seg.w, NORM_FG) > 0);
        // Barre vide à 0 %.
        v.widgets = vec![widget(WidgetKind::CpuUsage, WidgetValue::CpuUsage(0))];
        let p = draw(&v, 1280, 1, &colors);
        assert_eq!(p.pixel(seg.x, y + 1), NORM_BG);
        assert_eq!(p.pixel(seg.x + PROGRESS_PAD - 1, y + 1), NORM_BG);
    }

    #[test]
    fn battery_draws_bar_and_percent() {
        let colors = Config::default().colors;
        let mut v = view();
        v.widgets = vec![widget(WidgetKind::Battery, WidgetValue::Battery { percent: 50, charging: true })];
        let seg = widget_segment(&v, 1280);
        let y = (BAR_HEIGHT - PROGRESS_H) / 2;
        let bar_w = seg.w - textw(&widget_text(&v.widgets[0]));
        let p = draw(&v, 1280, 1, &colors);
        // Barre à 50 % : la moitié gauche est pleine, la droite éteinte.
        assert_eq!(p.pixel(seg.x, y + 1), NORM_FG);
        assert_eq!(p.pixel(seg.x + bar_w - 1, y + 1), NORM_BG);
        // Texte «  50+ » à droite de la barre.
        assert!(count(&p, seg.x + bar_w, seg.x + seg.w, NORM_FG) > 0);
    }

    #[test]
    fn systray_draws_one_icon_per_entry() {
        let colors = Config::default().colors;
        let mut v = view();
        v.widgets = vec![widget(WidgetKind::Systray, WidgetValue::Systray(3))];
        let seg = widget_segment(&v, 1280);
        let size = BOX_SIZE;
        let y = (BAR_HEIGHT - size) / 2;
        let p = draw(&v, 1280, 1, &colors);
        for k in 0..3 {
            let ix = seg.x + k as i32 * SYSTRAY_ICON_W + (SYSTRAY_ICON_W - size) / 2;
            // Carré creux : contour allumé, intérieur éteint.
            assert_eq!(p.pixel(ix, y), NORM_FG);
            assert_eq!(p.pixel(ix + size - 1, y + size - 1), NORM_FG);
            assert_eq!(p.pixel(ix + 1, y + 1), NORM_BG);
        }
    }

    #[test]
    fn clickable_widget_uses_sel_scheme() {
        let colors = Config::default().colors;
        let mut v = view();
        v.widgets = vec![widget(WidgetKind::Power, WidgetValue::Power)];
        let seg = widget_segment(&v, 1280);
        let p = draw(&v, 1280, 1, &colors);
        // Fond et texte sur le schéma de sélection.
        assert_eq!(p.pixel(seg.x, 0), SEL_BG);
        assert!(count(&p, seg.x, seg.x + seg.w, SEL_FG) > 0);
    }

    #[test]
    fn time_widget_draws_text() {
        let colors = Config::default().colors;
        let mut v = view();
        v.widgets = vec![widget(WidgetKind::Time, WidgetValue::Time("12:00".into()))];
        let seg = widget_segment(&v, 1280);
        let p = draw(&v, 1280, 1, &colors);
        // Texte sur le schéma normal.
        assert_eq!(p.pixel(seg.x, 0), NORM_BG);
        assert!(count(&p, seg.x, seg.x + seg.w, NORM_FG) > 0);
    }
}
