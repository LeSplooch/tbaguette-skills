//! /excuses/: every skill's own "Red flags" lines on one page, by family. Each
//! is the thought an agent has just before it skips the skill, so the page is
//! read the other way round: find the excuse, then the skill that answers it.
//!
//! Built from the rendered skill pages, so it cannot say anything they do not.
//! Nothing links here yet.

use super::shell::{self, Page};
use super::{escape_html, PageCtx, BRAND_ATELIER_TEXT, EXCUSES_PATH};

const TITLE: &str = "Excuses";
const HEADING: &str = "<h2 id=\"red-flags\">Red flags</h2>";

/// The list under a skill page's "Red flags" heading, its in-page links
/// pointed back at that page. `None` for a skill without one.
fn red_flags(body_html: &str, skill_url: &str) -> Option<String> {
    let after = &body_html[body_html.find(HEADING)? + HEADING.len()..];
    let section = &after[..after.find("<h2").unwrap_or(after.len())];
    Some(
        section
            .trim()
            .replace("href=\"#", &format!("href=\"{skill_url}#")),
    )
}

/// List items, plus the body rows of the skills that wrote theirs as a table.
fn count_lines(flags: &str) -> usize {
    let rows = flags.matches("<tr>").count() - flags.matches("<thead>").count();
    flags.matches("<li>").count() + rows
}

pub fn excuses(ctx: &PageCtx) -> String {
    let mut families = String::new();
    let (mut lines, mut skills) = (0, 0);
    for category in ctx.categories {
        let mut blocks = String::new();
        for slug in category.skill_slugs {
            let Some(entry) = ctx.skills.get(*slug) else {
                continue;
            };
            let url = ctx.skill_url(slug);
            let Some(flags) = red_flags(&entry.rendered.body_html, &url) else {
                continue;
            };
            lines += count_lines(&flags);
            skills += 1;
            blocks.push_str(&format!(
                "<h3 id=\"{slug}\"><a class=\"skill-link\" href=\"{url}#red-flags\"><code>{slug}</code></a></h3>\n{flags}\n"
            ));
        }
        if !blocks.is_empty() {
            families.push_str(&format!(
                "<h2 id=\"{}\">{}</h2>\n{blocks}",
                category.slug,
                escape_html(category.title)
            ));
        }
    }
    let lede = format!(
        "{lines} lines from {skills} skills: the things an agent hears itself say just before it skips one."
    );
    let article = format!(
        r#"<article class="container skill-article">
<div class="page-layout">
<div class="page-layout__main">
<h1>{TITLE}</h1>
<p>{lede}</p>
{families}</div>
</div>
</article>"#
    );
    let title = format!("{TITLE} — {BRAND_ATELIER_TEXT}");
    shell::document(
        ctx,
        &Page {
            title: &title,
            meta_description: &lede,
            body_class: "page-skill",
            path_suffix: EXCUSES_PATH,
            main_html: &article,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_only_the_red_flags_list_and_repoints_its_anchors() {
        let body = "<h2 id=\"a\">A</h2><p>x</p><h2 id=\"red-flags\">Red flags</h2>\n<ul><li><a href=\"#ref-y\">y</a></li></ul>\n<h2 id=\"b\">B</h2>";
        assert_eq!(
            red_flags(body, "/skills/s/").unwrap(),
            "<ul><li><a href=\"/skills/s/#ref-y\">y</a></li></ul>"
        );
        assert_eq!(count_lines("<ul><li>a</li></ul><table><thead><tr></tr></thead><tbody><tr></tr><tr></tr></tbody></table>"), 3);
        assert_eq!(red_flags("<h2 id=\"a\">A</h2>", "/skills/s/"), None);
    }
}
