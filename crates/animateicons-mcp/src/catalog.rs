//! Icon catalog resolution, ranked bilingual fuzzy search, and inspection.

use animateicons_core::{Icon, Library, Node};
use serde::Serialize;

use crate::McpError;

/// Compact summary of a matched icon returned by [`search_icons`].
#[derive(Debug, Clone, Serialize)]
pub struct IconSummary {
    /// AnimateIcons registry identifier (e.g. `"lu-bell-ring"`).
    pub id: &'static str,
    /// Human-readable icon name (e.g. `"bell-ring"`).
    pub name: &'static str,
    /// Rust enum variant path (e.g. `"Icon::LuBellRing"`).
    pub variant: String,
    /// Source library (`"lucide"` or `"huge"`).
    pub library: &'static str,
    /// Base animation duration in seconds.
    pub duration_secs: f32,
    /// Relevance score used for ranking (higher is better).
    pub score: u32,
}

/// Structural and licensing details for a single icon returned by [`icon_details`].
#[derive(Debug, Clone, Serialize)]
pub struct IconDetails {
    /// AnimateIcons registry identifier (e.g. `"lu-bell-ring"`).
    pub id: &'static str,
    /// Human-readable icon name (e.g. `"bell-ring"`).
    pub name: &'static str,
    /// Rust enum variant path (e.g. `"Icon::LuBellRing"`).
    pub variant: String,
    /// Source library (`"lucide"` or `"huge"`).
    pub library: &'static str,
    /// Upstream icon license summary.
    pub license: &'static str,
    /// Square SVG `viewBox` size.
    pub view_box: f64,
    /// Base SVG `stroke-width` in `viewBox` units.
    pub stroke_width: f64,
    /// Total animation duration in seconds (at `duration_scale = 1.0`).
    pub total_duration_secs: f32,
    /// Total number of leaf vector shapes in the icon.
    pub shapes: usize,
    /// Total number of `<g>` group nodes in the icon.
    pub groups: usize,
    /// Number of nodes (root, groups, or shapes) with animation tracks.
    pub animated_nodes: usize,
    /// Whether any shape in the icon uses fill rendering.
    pub uses_fill: bool,
    /// Whether any shape in the icon uses stroke rendering.
    pub uses_stroke: bool,
    /// Whether any shape uses `stroke-dasharray`, `stroke-dashoffset`, or `pathLength`.
    pub uses_dash_or_path_length: bool,
}

/// Resolves an icon by ID (`"lu-bell-ring"`), short name (`"bell-ring"`),
/// or Rust enum variant (`"LuBellRing"`, `"Icon::LuBellRing"`,
/// `"animateicons_core::Icon::LuBellRing"`, `"animateicons::Icon::LuBellRing"`).
#[must_use]
pub fn resolve_icon(query: &str) -> Option<Icon> {
    let mut q = query.trim();
    if q.is_empty() {
        return None;
    }

    for prefix in [
        "animateicons_core::Icon::",
        "animateicons::Icon::",
        "Icon::",
    ] {
        if let Some(rest) = q.strip_prefix(prefix) {
            q = rest.trim();
            break;
        }
    }

    if let Some(icon) = Icon::from_id(q) {
        return Some(icon);
    }

    let q_lower = q.to_ascii_lowercase();
    if let Some(icon) = Icon::from_id(&q_lower) {
        return Some(icon);
    }

    // Case-insensitive match on variant name (e.g. "lubellring" / "LuBellRing").
    for &ic in Icon::ALL {
        let variant = format!("{ic:?}");
        if variant.eq_ignore_ascii_case(q) {
            return Some(ic);
        }
    }

    // Normalized alphanumeric lowercase match (stripping `-`, `_`, whitespace, etc.).
    let norm_q = normalize_alnum(q);
    if norm_q.is_empty() {
        return None;
    }

    for &ic in Icon::ALL {
        let variant_norm = normalize_alnum(&format!("{ic:?}"));
        let id_norm = normalize_alnum(ic.id());
        if variant_norm == norm_q || id_norm == norm_q {
            return Some(ic);
        }
    }

    Icon::ALL
        .iter()
        .find(|&&ic| normalize_alnum(ic.name()) == norm_q)
        .copied()
}

/// Resolves `query` to an [`Icon`] or returns [`McpError::IconNotFound`] with
/// up to 5 ranked suggestions.
pub fn resolve_or_suggest(query: &str) -> Result<Icon, McpError> {
    if let Some(icon) = resolve_icon(query) {
        return Ok(icon);
    }
    let suggestions = search_icons(query, None, 5)
        .into_iter()
        .map(|item| item.id.to_string())
        .collect();
    Err(McpError::IconNotFound {
        query: query.to_string(),
        suggestions,
    })
}

/// Searches all icons with ranked fuzzy matching and bilingual EN/ES/CA UI synonyms.
#[must_use]
pub fn search_icons(query: &str, library: Option<Library>, limit: usize) -> Vec<IconSummary> {
    if limit == 0 {
        return Vec::new();
    }

    let folded = fold_accents(query.trim());
    let norm_q = normalize_alnum(&folded);
    let tokens = tokenize_words(&folded);

    let mut matches: Vec<(u32, Icon)> = Vec::new();

    if tokens.is_empty() && norm_q.is_empty() {
        for &ic in Icon::ALL {
            if library.is_some_and(|lib| ic.library() != lib) {
                continue;
            }
            matches.push((100, ic));
            if matches.len() >= limit {
                break;
            }
        }
        return matches
            .into_iter()
            .map(|(score, ic)| to_summary(ic, score))
            .collect();
    }

    let dash_q = tokens.join("-");
    let expanded_synonyms = expand_synonyms(&tokens);

    for &ic in Icon::ALL {
        if library.is_some_and(|lib| ic.library() != lib) {
            continue;
        }
        let score = score_icon(ic, &dash_q, &norm_q, &tokens, &expanded_synonyms);
        if score > 0 {
            matches.push((score, ic));
        }
    }

    matches.sort_by(|(sa, a), (sb, b)| {
        sb.cmp(sa)
            .then_with(|| a.name().len().cmp(&b.name().len()))
            .then_with(|| a.id().cmp(b.id()))
    });
    matches.truncate(limit);

    matches
        .into_iter()
        .map(|(score, ic)| to_summary(ic, score))
        .collect()
}

/// Inspects structural geometry, animation tracks, and licensing for `icon`.
#[must_use]
pub fn icon_details(icon: Icon) -> IconDetails {
    let def = icon.def();
    let mut stats = NodeStats::default();
    if def.root_anim.is_some() {
        stats.animated_nodes += 1;
    }
    for node in def.children {
        stats.visit(node);
    }

    let (library, license) = match icon.library() {
        Library::Lucide => ("lucide", "ISC (Lucide) / MIT (AnimateIcons, Feather)"),
        Library::Huge => ("huge", "MIT (Hugeicons Free, AnimateIcons)"),
    };

    IconDetails {
        id: def.id,
        name: def.name,
        variant: format!("Icon::{icon:?}"),
        library,
        license,
        view_box: def.view_box,
        stroke_width: def.stroke_width,
        total_duration_secs: def.total_duration(),
        shapes: stats.shapes,
        groups: stats.groups,
        animated_nodes: stats.animated_nodes,
        uses_fill: stats.uses_fill,
        uses_stroke: stats.uses_stroke,
        uses_dash_or_path_length: stats.uses_dash_or_path_length,
    }
}

#[derive(Default)]
struct NodeStats {
    shapes: usize,
    groups: usize,
    animated_nodes: usize,
    uses_fill: bool,
    uses_stroke: bool,
    uses_dash_or_path_length: bool,
}

impl NodeStats {
    fn visit(&mut self, node: &Node) {
        match node {
            Node::Shape {
                filled,
                stroked,
                stroke_dasharray,
                anim,
                ..
            } => {
                self.shapes += 1;
                self.uses_fill |= *filled;
                self.uses_stroke |= *stroked;
                if stroke_dasharray.is_some() {
                    self.uses_dash_or_path_length = true;
                }
                if let Some(anim) = anim {
                    self.animated_nodes += 1;
                    if anim.stroke_dashoffset.is_some() || anim.path_length.is_some() {
                        self.uses_dash_or_path_length = true;
                    }
                }
            }
            Node::Group { anim, children } => {
                self.groups += 1;
                if anim.is_some() {
                    self.animated_nodes += 1;
                }
                for child in *children {
                    self.visit(child);
                }
            }
        }
    }
}

fn to_summary(icon: Icon, score: u32) -> IconSummary {
    let library = match icon.library() {
        Library::Lucide => "lucide",
        Library::Huge => "huge",
    };
    IconSummary {
        id: icon.id(),
        name: icon.name(),
        variant: format!("Icon::{icon:?}"),
        library,
        duration_secs: icon.def().total_duration(),
        score,
    }
}

fn score_icon(
    icon: Icon,
    dash_q: &str,
    norm_q: &str,
    tokens: &[String],
    synonyms: &[&'static str],
) -> u32 {
    let id = icon.id();
    let name = icon.name();
    let name_norm = normalize_alnum(name);
    let id_norm = normalize_alnum(id);

    // 1. Exact match
    if (!dash_q.is_empty() && (name == dash_q || id == dash_q))
        || (!norm_q.is_empty() && (name_norm == norm_q || id_norm == norm_q))
    {
        return 10_000;
    }

    // 2. Prefix match
    if (!dash_q.is_empty() && (name.starts_with(dash_q) || id.starts_with(dash_q)))
        || (!norm_q.is_empty() && (name_norm.starts_with(norm_q) || id_norm.starts_with(norm_q)))
    {
        return 7_500;
    }

    let name_words: Vec<&str> = name.split('-').collect();

    // 3. Word-token exact match
    if !tokens.is_empty() {
        let all_words_exact = tokens
            .iter()
            .all(|tok| name_words.contains(&tok.as_str()));
        if all_words_exact {
            return if tokens.len() > 1 { 6_200 } else { 5_600 };
        }

        // 4. Multi-token substring match (all tokens appear in name/id)
        let all_tokens_sub = tokens
            .iter()
            .all(|tok| name.contains(tok.as_str()) || id.contains(tok.as_str()));
        if all_tokens_sub && tokens.len() > 1 {
            return 4_600;
        }
    }

    // 5. Substring match
    if (!dash_q.is_empty() && (name.contains(dash_q) || id.contains(dash_q)))
        || (!norm_q.is_empty() && (name_norm.contains(norm_q) || id_norm.contains(norm_q)))
    {
        return 3_600;
    }

    // 6. Bilingual EN/ES/CA synonym expansion
    let mut best_syn = 0_u32;
    for &syn in synonyms {
        if name == syn {
            best_syn = best_syn.max(2_900);
        } else if name.starts_with(syn) {
            best_syn = best_syn.max(2_400);
        } else if name_words.contains(&syn) {
            best_syn = best_syn.max(2_000);
        } else if name.contains(syn) {
            best_syn = best_syn.max(1_500);
        }
    }
    if best_syn > 0 {
        return best_syn;
    }

    // 7. Partial multi-token match
    if tokens.len() > 1 {
        let matched = tokens
            .iter()
            .filter(|tok| name.contains(tok.as_str()) || id.contains(tok.as_str()))
            .count() as u32;
        if matched > 0 {
            return matched * 400;
        }
    }

    0
}

fn expand_synonyms(tokens: &[String]) -> Vec<&'static str> {
    let mut out = Vec::new();
    for tok in tokens {
        let targets: &[&'static str] = match tok.as_str() {
            "notification" | "notifications" | "notificacion" | "notificaciones"
            | "notificacio" | "notificacions" | "campana" | "alerta" | "aviso" => &["bell"],
            "gear" | "cog" | "config" | "configuration" | "configuracion" | "configuracio"
            | "ajustes" | "ajuste" | "opciones" | "opcions" | "preferences" => &["settings"],
            "delete" | "remove" | "borrar" | "eliminar" | "esborrar" | "papelera" | "basura"
            | "brossa" => &["trash"],
            "reload" | "recargar" | "recarregar" | "actualizar" | "actualitzar" | "sync"
            | "sincronizar" => &["refresh", "rotate"],
            "home" | "inicio" | "inici" | "casa" => &["house", "home"],
            "close" | "cerrar" | "tancar" | "cancel" | "cancelar" => &["x", "close"],
            "folder" | "carpeta" | "directorio" | "directori" => &["folder"],
            "mail" | "email" | "correo" | "correu" | "mensaje" | "missatge" => &["mail", "send"],
            "search" | "find" | "buscar" | "cercar" | "lupa" => &["search"],
            "download" | "descargar" | "descarregar" | "bajar" => &["download"],
            "upload" | "subir" | "pujar" => &["upload"],
            "usuario" | "usuari" | "perfil" | "profile" | "account" | "cuenta" | "compte" => {
                &["user"]
            }
            "candado" | "bloqueo" | "seguridad" | "seguretat" | "security" => &["lock", "shield"],
            "ojo" | "ull" | "ver" | "veure" | "mostrar" => &["eye"],
            "corazon" | "cor" | "favorito" | "favorit" | "like" => &["heart"],
            "estrella" | "estrela" => &["star"],
            "calendario" | "calendari" | "fecha" | "data" => &["calendar"],
            "reloj" | "rellotge" | "hora" | "time" => &["clock", "alarm"],
            "editar" | "edit" | "lapiz" | "llapis" | "write" => &["pencil", "pen"],
            "archivo" | "arxiu" | "fitxer" | "documento" | "document" => &["file"],
            "aceptar" | "acceptar" | "validar" | "listo" | "ok" => &["check"],
            "flecha" | "fletxa" => &["arrow"],
            "sol" | "claro" | "clar" | "light" => &["sun"],
            "luna" | "lluna" | "oscuro" | "fosc" | "dark" => &["moon"],
            "volumen" | "volum" | "sonido" | "so" | "audio" => &["volume"],
            "compartir" => &["share"],
            "copiar" => &["copy"],
            "guardar" | "desar" => &["save"],
            "imprimir" => &["printer"],
            "enlace" | "enllac" => &["link"],
            "carrito" | "cistella" | "comprar" | "shop" => &["shopping"],
            _ => &[],
        };
        for &target in targets {
            if !out.contains(&target) {
                out.push(target);
            }
        }
    }
    out
}

fn fold_accents(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' | 'Á' | 'À' | 'Ä' | 'Â' => 'a',
            'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'Ó' | 'Ò' | 'Ö' | 'Ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => 'u',
            'ñ' | 'Ñ' => 'n',
            'ç' | 'Ç' => 'c',
            other => other.to_ascii_lowercase(),
        })
        .collect()
}

fn normalize_alnum(input: &str) -> String {
    fold_accents(input)
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect()
}

fn tokenize_words(folded: &str) -> Vec<String> {
    folded
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_icon_accepts_multiple_formats() -> Result<(), McpError> {
        let expected = Icon::LuBellRing;
        assert_eq!(resolve_icon("lu-bell-ring"), Some(expected));
        assert_eq!(resolve_icon("bell-ring"), Some(expected));
        assert_eq!(resolve_icon("LuBellRing"), Some(expected));
        assert_eq!(resolve_icon("lubellring"), Some(expected));
        assert_eq!(resolve_icon("Icon::LuBellRing"), Some(expected));
        assert_eq!(
            resolve_icon("animateicons_core::Icon::LuBellRing"),
            Some(expected)
        );
        assert_eq!(
            resolve_icon("animateicons::Icon::LuBellRing"),
            Some(expected)
        );
        assert_eq!(resolve_icon("hu-bell-ring"), Some(Icon::HuBellRing));
        Ok(())
    }

    #[test]
    fn bilingual_synonyms_find_expected_icons() {
        let notif = search_icons("notificación", None, 5);
        assert!(notif.iter().any(|i| i.name.contains("bell")));

        let campana = search_icons("campana", None, 5);
        assert!(campana.iter().any(|i| i.name.contains("bell")));

        let ajustes = search_icons("configuració", None, 5);
        assert!(ajustes.iter().any(|i| i.name.contains("settings")));

        let borrar = search_icons("esborrar", None, 5);
        assert!(borrar.iter().any(|i| i.name.contains("trash")));

        let reload = search_icons("recargar", None, 5);
        assert!(reload.iter().any(|i| i.name.contains("refresh")));

        let close = search_icons("tancar", None, 5);
        assert!(close.iter().any(|i| i.name == "x"));
    }

    #[test]
    fn icon_details_reports_expected_fields() {
        let details = icon_details(Icon::LuBellRing);
        assert_eq!(details.id, "lu-bell-ring");
        assert_eq!(details.library, "lucide");
        assert!(details.shapes >= 1);
        assert!(details.uses_stroke);
        assert!(details.total_duration_secs > 0.0);
    }
}
