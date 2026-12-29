//! Widgets de la barre avancée : **types déclaratifs, sans E/S**.
//!
//! Ce module ne définit que la **forme** des widgets. Le noyau stocke leur
//! état ; les **valeurs** (battement, horloge, occupation CPU/RAM…) sont
//! fournies par le compositeur via [`crate::model::Wm::set_widgets`] et
//! rendues par [`crate::bar::draw`].
//!
//! Le dessin des widgets (texte, barres de progression, pictogrammes) est
//! réalisé dans [`crate::bar`] ; ces types sont partagés par le modèle, le
//! rendu et le compositeur.

/// Largeur d'une icône de systray, en pixels logiques (carré).
///
/// Les icônes sont rendues dans une zone dédiée ; cette largeur fixe la
/// place réservée à chacune.
pub const SYSTRAY_ICON_W: i32 = 18;

/// Type d'un widget de la barre avancée.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WidgetKind {
    /// Pourcentage et état de chargement de la batterie.
    Battery,
    /// Horloge (texte déjà formaté par le compositeur).
    Time,
    /// Occupation CPU, avec barre de progression.
    CpuUsage,
    /// Occupation RAM, avec barre de progression.
    RamUsage,
    /// Emplacement des icônes de systray.
    Systray,
    /// Bouton power clicable.
    Power,
    /// Accès au menu de configuration intégré.
    Config,
    /// « autre tool » générique (volume, luminosité, réseau…).
    Tool,
}

/// Valeur d'un widget, fournie par le compositeur.
///
/// Chaque variante porte les données nécessaires au calcul de la largeur
/// (via [`crate::bar::widget_width`]) et, plus tard, au dessin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WidgetValue {
    /// Battement : pourcentage `0..=100` et état de chargement.
    Battery {
        /// Pourcentage (0..=100 ; -1 = batterie absente).
        percent: i32,
        /// En charge.
        charging: bool,
    },
    /// Horloge : texte déjà formaté.
    Time(String),
    /// Occupation CPU : pourcentage `0..=100`.
    CpuUsage(i32),
    /// Occupation RAM : pourcentage `0..=100`.
    RamUsage(i32),
    /// Systray : nombre d'icônes à rendre dans la zone.
    Systray(usize),
    /// Bouton power : action déclenchée au clic (gérée par le compositeur).
    Power,
    /// Menu de configuration : action déclenchée au clic.
    Config,
    /// Tool générique : texte affiché et action déclenchée au clic.
    Tool(String),
}

/// Un widget de la barre : son type et sa valeur courante.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Widget {
    /// Nature du widget.
    pub kind: WidgetKind,
    /// Valeur fournie par le compositeur.
    pub value: WidgetValue,
}

impl Widget {
    /// Crée un widget à partir d'un type et d'une valeur.
    pub fn new(kind: WidgetKind, value: WidgetValue) -> Self {
        Widget { kind, value }
    }

    /// Le widget est-il interactif (clic déclenche une action) ?
    ///
    /// Les widgets d'information (battement, heure, CPU, RAM) et le systray
    /// (zone d'affichage des icônes) ne sont pas cliquables ; les boutons
    /// power, config et tool le sont. Le compositeur utilise cette méthode
    /// pour décider du schéma de rendu et de la cible d'un clic.
    pub fn is_clickable(&self) -> bool {
        matches!(self.kind, WidgetKind::Power | WidgetKind::Config | WidgetKind::Tool)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clickable_widgets() {
        assert!(Widget::new(WidgetKind::Power, WidgetValue::Power).is_clickable());
        assert!(Widget::new(WidgetKind::Config, WidgetValue::Config).is_clickable());
        assert!(Widget::new(WidgetKind::Tool, WidgetValue::Tool("x".into())).is_clickable());
    }

    #[test]
    fn non_clickable_widgets() {
        assert!(!Widget::new(WidgetKind::Battery, WidgetValue::Battery { percent: 50, charging: false }).is_clickable());
        assert!(!Widget::new(WidgetKind::Time, WidgetValue::Time("12:00".into())).is_clickable());
        assert!(!Widget::new(WidgetKind::CpuUsage, WidgetValue::CpuUsage(10)).is_clickable());
        assert!(!Widget::new(WidgetKind::RamUsage, WidgetValue::RamUsage(10)).is_clickable());
        // Le systray est une zone d'affichage, pas un bouton.
        assert!(!Widget::new(WidgetKind::Systray, WidgetValue::Systray(3)).is_clickable());
    }

    #[test]
    fn widget_values_compare() {
        assert_eq!(
            Widget::new(WidgetKind::Battery, WidgetValue::Battery { percent: 80, charging: true }),
            Widget::new(WidgetKind::Battery, WidgetValue::Battery { percent: 80, charging: true })
        );
        assert_ne!(
            Widget::new(WidgetKind::Battery, WidgetValue::Battery { percent: 80, charging: true }),
            Widget::new(WidgetKind::Battery, WidgetValue::Battery { percent: 80, charging: false })
        );
    }
}
