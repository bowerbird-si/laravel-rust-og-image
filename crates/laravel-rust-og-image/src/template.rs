use crate::{OgCard, OgImageError};

/// A template that turns a card into SVG markup. Closures with the same signature also implement
/// this trait.
///
/// ```
/// use laravel_rust_og_image::{OgCard, OgTemplate, escape_xml};
///
/// let template = |card: &OgCard| Ok(format!("<title>{}</title>", escape_xml(&card.title)));
/// assert_eq!(template.render_svg(&OgCard::new("News & updates"))?, "<title>News &amp; updates</title>");
/// # Ok::<(), laravel_rust_og_image::OgImageError>(())
/// ```
pub trait OgTemplate {
    /// Generate SVG for this card. Escape interpolated text with [`escape_xml`].
    ///
    /// ```
    /// use laravel_rust_og_image::{DefaultTemplate, OgCard, OgTemplate};
    /// let svg = DefaultTemplate.render_svg(&OgCard::new("Update"))?;
    /// assert!(svg.starts_with("<svg"));
    /// # Ok::<(), laravel_rust_og_image::OgImageError>(())
    /// ```
    fn render_svg(&self, card: &OgCard) -> Result<String, OgImageError>;
}

impl<F> OgTemplate for F
where
    F: Fn(&OgCard) -> Result<String, OgImageError>,
{
    fn render_svg(&self, card: &OgCard) -> Result<String, OgImageError> {
        self(card)
    }
}

/// A gradient-backed layout with a wrapped title and optional eyebrow, subtitle, and footer.
///
/// The layout scales proportionally to fit the output dimensions. Text uses the generic
/// `sans-serif` family, mapped to Open Sans in the default bundled renderer. The title occupies
/// up to three lines, the subtitle up to two, and each other field up to one. Overflow is
/// truncated with an ellipsis.
///
/// ```
/// use laravel_rust_og_image::{DefaultTemplate, OgCard, OgTemplate};
/// let svg = DefaultTemplate.render_svg(&OgCard::new("Update").dimensions(600, 315))?;
/// assert!(svg.contains(r#"width="600" height="315""#));
/// # Ok::<(), laravel_rust_og_image::OgImageError>(())
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultTemplate;

impl OgTemplate for DefaultTemplate {
    fn render_svg(&self, card: &OgCard) -> Result<String, OgImageError> {
        let OgCard {
            width, height, theme, ..
        } = card;
        if *width == 0 || *height == 0 {
            return Err(OgImageError::InvalidDimensions);
        }
        let start = theme.background_start_hex();
        let end = theme.background_end_hex();
        let accent = theme.accent_hex();
        let mut svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">
  <defs>
    <linearGradient id="background" x2="100%" y2="100%">
      <stop offset="0" stop-color="{start}"/>
      <stop offset="1" stop-color="{end}"/>
    </linearGradient>
  </defs>
  <rect width="100%" height="100%" fill="url(#background)"/>
  <svg width="100%" height="100%" viewBox="0 0 1200 630">
    <defs>
      <clipPath id="text-area"><rect x="96" y="75" width="1008" height="500"/></clipPath>
    </defs>
    <rect x="96" y="80" width="48" height="5" rx="2.5" fill="{accent}"/>
    <g font-family="sans-serif" clip-path="url(#text-area)">
"#
        );

        let eyebrow = wrap_text(card.eyebrow.as_deref().unwrap_or_default(), 370, 1);
        let title = wrap_text(&card.title, 190, 3);
        let subtitle = wrap_text(card.subtitle.as_deref().unwrap_or_default(), 340, 2);
        let footer = wrap_text(card.footer.as_deref().unwrap_or_default(), 430, 1);
        push_text(&mut svg, &eyebrow, 132, 26, 34, 700, accent);
        let title_start = 312 - (title.len().saturating_sub(1) * 32);
        push_text(&mut svg, &title, title_start, 52, 64, 700, theme.title_hex());
        let subtitle_start = if title.is_empty() {
            312
        } else {
            title_start + (title.len() - 1) * 64 + 58
        };
        push_text(
            &mut svg,
            &subtitle,
            subtitle_start,
            29,
            38,
            400,
            theme.muted_hex(),
        );
        push_text(&mut svg, &footer, 547, 23, 30, 400, theme.muted_hex());

        svg.push_str("    </g>\n  </svg>\n</svg>");
        Ok(svg)
    }
}

fn push_text(
    svg: &mut String,
    lines: &[String],
    y: usize,
    font_size: usize,
    line_height: usize,
    weight: u16,
    color: &str,
) {
    for (index, line) in lines.iter().enumerate() {
        let baseline = y + index * line_height;
        let text = escape_xml(line);
        svg.push_str(&format!(
            "      <text x=\"96\" y=\"{baseline}\" font-size=\"{font_size}\" font-weight=\"{weight}\" fill=\"{color}\">{text}</text>\n"
        ));
    }
}

// Approximate advance widths in tenths of an em. The template's clip path keeps
// substituted fonts or wider glyphs inside the text area.
fn advance_units(ch: char) -> usize {
    match ch {
        ' ' | 'i' | 'j' | 'l' | 'I' | '.' | ',' | ':' | ';' | '!' | '\'' | '|' => 4,
        'm' | 'w' | 'M' | 'W' | '@' | '…' => 11,
        ch if ch.is_ascii_uppercase() => 8,
        ch if ch.is_ascii() => 7,
        _ => 12,
    }
}

fn wrap_text(text: &str, budget: usize, max_lines: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut used = 0;
    for word in text.split(|ch: char| ch.is_whitespace() && is_xml_char(ch)) {
        let chars = word.chars().filter(|ch| is_xml_char(*ch));
        let word_units: usize = chars.clone().take(budget).map(advance_units).sum();
        if word_units == 0 {
            continue;
        }
        if !line.is_empty() && used + advance_units(' ') + word_units <= budget {
            line.push(' ');
            used += advance_units(' ');
        } else if !line.is_empty() {
            if lines.len() + 1 == max_lines {
                lines.push(with_ellipsis(line, used, budget));
                return lines;
            }
            lines.push(std::mem::take(&mut line));
            used = 0;
        }

        for ch in chars {
            let advance = advance_units(ch);
            if used + advance > budget {
                if lines.len() + 1 == max_lines {
                    lines.push(with_ellipsis(line, used, budget));
                    return lines;
                }
                lines.push(std::mem::take(&mut line));
                used = 0;
            }
            line.push(ch);
            used += advance;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

fn with_ellipsis(mut line: String, mut used: usize, budget: usize) -> String {
    while used + advance_units('…') > budget {
        let Some(ch) = line.pop() else { break };
        used -= advance_units(ch);
    }
    line.truncate(line.trim_end().len());
    line.push('…');
    line
}

fn is_xml_char(ch: char) -> bool {
    matches!(ch, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')
}

/// Escape XML text or attribute values and discard characters forbidden by XML 1.0.
///
/// ```
/// use laravel_rust_og_image::escape_xml;
/// assert_eq!(escape_xml("<a> & \"b\"\u{0}"), "&lt;a&gt; &amp; &quot;b&quot;");
/// ```
pub fn escape_xml(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len());
    for ch in input.chars().filter(|ch| is_xml_char(*ch)) {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            _ => escaped.push(ch),
        }
    }
    escaped
}
