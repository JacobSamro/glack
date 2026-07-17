use gpui::*;

/// Render Slack mrkdwn formatted text as a series of styled spans.
/// Supports: *bold*, _italic_, `code`, ~strikethrough~, <url|label> links, <@user> mentions.
pub fn render_mrkdwn(text: &str, user_cache: &std::collections::HashMap<String, crate::types::User>) -> impl IntoElement {
    let mut elements: Vec<AnyElement> = Vec::new();
    let mut chars = text.chars().peekable();
    let mut current = String::new();

    while let Some(ch) = chars.next() {
        match ch {
            '*' => {
                if !current.is_empty() {
                    elements.push(span_normal(&current));
                    current.clear();
                }
                let inner = collect_until(&mut chars, '*');
                if !inner.is_empty() {
                    elements.push(span_bold(&inner));
                }
            }
            '_' => {
                if !current.is_empty() {
                    elements.push(span_normal(&current));
                    current.clear();
                }
                let inner = collect_until(&mut chars, '_');
                if !inner.is_empty() {
                    elements.push(span_italic(&inner));
                }
            }
            '`' => {
                if !current.is_empty() {
                    elements.push(span_normal(&current));
                    current.clear();
                }
                let inner = collect_until(&mut chars, '`');
                if !inner.is_empty() {
                    elements.push(span_code(&inner));
                }
            }
            '~' => {
                if !current.is_empty() {
                    elements.push(span_normal(&current));
                    current.clear();
                }
                let inner = collect_until(&mut chars, '~');
                if !inner.is_empty() {
                    elements.push(span_strike(&inner));
                }
            }
            '<' => {
                if !current.is_empty() {
                    elements.push(span_normal(&current));
                    current.clear();
                }
                let inner = collect_until(&mut chars, '>');
                if inner.starts_with('@') {
                    // User mention <@U123>
                    let uid = &inner[1..];
                    let name = user_cache
                        .get(uid)
                        .map(|u| format!("@{}", u.display_name))
                        .unwrap_or_else(|| format!("@{uid}"));
                    elements.push(span_mention(&name));
                } else if inner.starts_with('#') {
                    // Channel mention <#C123|name>
                    let label = inner.split('|').nth(1).unwrap_or(&inner[1..]);
                    elements.push(span_mention(&format!("#{label}")));
                } else if let Some((_url, label)) = inner.split_once('|') {
                    elements.push(span_link(label));
                } else {
                    elements.push(span_link(&inner));
                }
            }
            _ => current.push(ch),
        }
    }

    if !current.is_empty() {
        elements.push(span_normal(&current));
    }

    div().flex().flex_wrap().gap(px(0.)).children(elements)
}

fn collect_until(chars: &mut std::iter::Peekable<std::str::Chars>, end: char) -> String {
    let mut s = String::new();
    for ch in chars.by_ref() {
        if ch == end {
            return s;
        }
        s.push(ch);
    }
    s
}

fn span_normal(text: &str) -> AnyElement {
    div()
        .text_sm()
        .text_color(rgb(0xd1d2d3))
        .child(text.to_string())
        .into_any_element()
}

fn span_bold(text: &str) -> AnyElement {
    div()
        .text_sm()
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(0xd1d2d3))
        .child(text.to_string())
        .into_any_element()
}

fn span_italic(text: &str) -> AnyElement {
    div()
        .text_sm()
        .italic()
        .text_color(rgb(0xd1d2d3))
        .child(text.to_string())
        .into_any_element()
}

fn span_code(text: &str) -> AnyElement {
    div()
        .text_sm()
        .px_1()
        .rounded_sm()
        .bg(rgb(0x2d2d3d))
        .text_color(rgb(0xe06c75))
        .child(text.to_string())
        .into_any_element()
}

fn span_strike(text: &str) -> AnyElement {
    div()
        .text_sm()
        .line_through()
        .text_color(rgb(0x8b8589))
        .child(text.to_string())
        .into_any_element()
}

fn span_link(text: &str) -> AnyElement {
    div()
        .text_sm()
        .text_color(rgb(0x1d9bd1))
        .child(text.to_string())
        .into_any_element()
}

fn span_mention(text: &str) -> AnyElement {
    div()
        .text_sm()
        .px_1()
        .rounded_sm()
        .bg(rgb(0x1b3a4b))
        .text_color(rgb(0x1d9bd1))
        .child(text.to_string())
        .into_any_element()
}
