use super::utils::{centered_rect, render_modal_container_at};
use crate::theme;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::Paragraph,
};

pub fn compute_help_modal_area(size: Rect) -> Rect {
    centered_rect(75, 80, size)
}

fn render_more_indicator(f: &mut Frame, area: Rect) {
    let label = " more ↓ ";
    let row = Rect {
        x: area.x + 2,
        y: area.y + area.height - 1,
        width: area.width.saturating_sub(4),
        height: 1,
    };
    let text = Paragraph::new(label)
        .style(Style::default().fg(theme::current().pink))
        .alignment(Alignment::Right);
    f.render_widget(text, row);
}

#[rustfmt::skip]
pub fn render_help_modal(f: &mut Frame, app: &crate::app::App, size: Rect) {
    let is_macos = cfg!(target_os = "macos");
    let opt_label = if is_macos { "opt" } else { "alt" };

    let icon = if app.user_data.config.ui.icons { "󰘥" } else { "" };
    let area = compute_help_modal_area(size);
    let inner = render_modal_container_at(
        f,
        area,
        icon,
        "keybindings",
        theme::current().pink,
        app.user_data.config.ui.rounded_borders,
    );

    if inner.width < 70 {
        let help_text = vec![
            Line::from(vec![Span::styled(
                " navigation",
                Style::default().fg(theme::current().violet).bold(),
            )]),
            Line::from("   j/k                 scroll down / up"),
            Line::from("   f/b                 scroll page down / up"),
            Line::from("   g/G                 jump to top / bottom"),
            Line::from("   ctrl-o/i            jump backward / forward in jumps"),
            Line::from("   ctrl-m / '          set mark / jump to mark (a-z)"),
            Line::from("   H/L                 history backward / forward"),
            Line::from("   T                   toggle article / talk page"),
            Line::from("   ]/[                 jump to next / prev heading"),
            Line::from("   o                   toggle table of contents"),
            Line::from(""),
            Line::from(vec![Span::styled(
                " links & selection",
                Style::default().fg(theme::current().violet).bold(),
            )]),
            Line::from("   tab/backtab         focus next / prev link"),
            Line::from("   enter               open link in current pane"),
            Line::from(format!("   {}-enter           open in background tab", opt_label)),
            Line::from("   t                   open link in new tab"),
            Line::from("   s/v                 open in horizontal / vertical split"),
            Line::from("   y                   copy focused link to clipboard"),
            Line::from("   Y                   copy article URL to clipboard"),
            Line::from("   w / W               open focused link / current article in browser"),
            Line::from("   V                   select text"),
            Line::from("   h                   add / remove highlight"),
            Line::from("   }/{                 next / prev highlight"),
            Line::from("   \"                   view highlights"),
            Line::from("   o (highlights)      open article from highlights column"),
            Line::from("   Y (highlights)      copy selected article URL"),
            Line::from(""),
            Line::from(vec![Span::styled(
                " panes & tabs",
                Style::default().fg(theme::current().violet).bold(),
            )]),
            Line::from("   x                   close active pane"),
            Line::from("   u                   reopen last closed tab/pane"),
            Line::from("   ctrl-w s/v          split pane horiz / vert"),
            Line::from("   ctrl-= / ctrl--     resize split width / height"),
            Line::from("   ctrl-h/j/k/l        navigate focus (or ctrl-w h/j/k/l)"),
            Line::from("   ctrl-shift-h/j/k/l  move active pane (or ctrl-w H/J/K/L)"),
            Line::from(format!("   {}-t               create new tab", opt_label)),
            Line::from(format!("   {}-h/l             switch to prev / next tab", opt_label)),
            Line::from(format!("   {}-0..9            switch to tab 1-10", opt_label)),
            Line::from("   %                   visit previous tab"),
            Line::from(""),
            Line::from(vec![Span::styled(
                " search",
                Style::default().fg(theme::current().violet).bold(),
            )]),
            Line::from("   ctrl-s              search wikipedia"),
            Line::from("   0..9                open search result directly"),
            Line::from("   i                   edit search query"),
            Line::from("   r                   open random article"),
            Line::from("   /                   in-page text search"),
            Line::from("   n/N                 jump to next / prev match"),
            Line::from(""),
            Line::from(vec![Span::styled(
                " custom lists",
                Style::default().fg(theme::current().violet).bold(),
            )]),
            Line::from("   m                   save to custom list"),
            Line::from("   M                   open saved lists viewer"),
            Line::from(""),
            Line::from(vec![Span::styled(
                " visual mode",
                Style::default().fg(theme::current().violet).bold(),
            )]),
            Line::from("   V                   enter / exit visual mode"),
            Line::from("   h/j/k/l             move cursor"),
            Line::from("   w/b/e               next / prev / end of word"),
            Line::from("   0/$                 line start / end"),
            Line::from("   g/G                 jump to top / bottom"),
            Line::from("   space           toggle selection anchor"),
            Line::from("   enter               highlight selection"),
            Line::from("   d                   define word under cursor"),
            Line::from("   y                   copy selection"),
            Line::from(""),
            Line::from(vec![Span::styled(
                " general",
                Style::default().fg(theme::current().violet).bold(),
            )]),
            Line::from("   : / ctrl-p          open command palette"),
            Line::from("   z                   toggle zen mode"),
            Line::from("   I                   toggle inline images"),
            Line::from("   c                   view article categories"),
            Line::from("   f/n/d/t             featured / news / history / trending"),
            Line::from("   a / A               play/pause / stop spoken audio"),
            Line::from("   < / >               seek audio backward / forward"),
            Line::from("   F                   toggle feed mode"),
            Line::from("   S                   restore session"),
            Line::from("   ,                   open settings dialog"),
            Line::from("   ?                   toggle help"),
            Line::from("   q                   quit wikid"),
        ];
        let max = help_text.len().saturating_sub(inner.height as usize);
        app.modals.help_scroll_max.set(max);
        let scroll = app.modals.help_scroll.min(max) as u16;
        f.render_widget(Paragraph::new(help_text).scroll((scroll, 0)), inner);
        if (scroll as usize) < max {
            render_more_indicator(f, area);
        }
    } else {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(50),
                Constraint::Length(2),
                Constraint::Percentage(50),
            ])
            .split(inner);

        let left_lines = vec![
            Line::from(vec![Span::styled(
                " navigation",
                Style::default().fg(theme::current().violet).bold(),
            )]),
            Line::from("   j/k                 scroll down / up"),
            Line::from("   f/b                 scroll page down / up"),
            Line::from("   g/G                 jump to top / bottom"),
            Line::from("   ctrl-o/i            jump backward / forward in jumps"),
            Line::from("   ctrl-m / '          set mark / jump to mark (a-z)"),
            Line::from("   H/L                 go backward / forward in history"),
            Line::from("   T                   toggle article / talk page"),
            Line::from("   ]/[                 jump to next / prev heading"),
            Line::from("   o                   toggle table of contents"),
            Line::from("   c                   view article categories"),
            Line::from(""),
            Line::from(vec![Span::styled(
                " links & selection",
                Style::default().fg(theme::current().violet).bold(),
            )]),
            Line::from("   tab/backtab         focus next / prev link"),
            Line::from("   enter               open link in current pane"),
            Line::from(format!("   {}-enter           open in background tab", opt_label)),
            Line::from("   t                   open link in new tab"),
            Line::from("   s/v                 open in horiz / vert split"),
            Line::from("   y                   copy link to clipboard"),
            Line::from("   Y                   copy article URL to clipboard"),
            Line::from("   w / W               open link / current article in browser"),
            Line::from("   V                   select text"),
            Line::from("   h                   add / remove highlight"),
            Line::from("   }/{                 next / prev highlight"),
            Line::from("   \"                   view highlights"),
            Line::from("   o (highlights)      open article from highlights column"),
            Line::from("   Y (highlights)      copy selected article URL"),
            Line::from(""),
            Line::from(vec![Span::styled(
                " general",
                Style::default().fg(theme::current().violet).bold(),
            )]),
            Line::from("   : / ctrl-p          open command palette"),
            Line::from("   z                   toggle zen mode"),
            Line::from("   I                   toggle inline images"),
            Line::from("   f/n/d/t             featured / news / history / trending"),
            Line::from("   a / A               play/pause / stop spoken audio"),
            Line::from("   < / >               seek audio backward / forward"),
            Line::from("   F                   toggle wikipedia feed mode"),
            Line::from("   S                   restore previous session"),
            Line::from("   ,                   open settings dialog"),
            Line::from("   ?                   toggle this help popup"),
            Line::from("   q                   quit wikid"),
        ];

        let right_lines = vec![
            Line::from(vec![Span::styled(
                " panes & tabs",
                Style::default().fg(theme::current().violet).bold(),
            )]),
            Line::from("   x                   close active pane"),
            Line::from("   u                   reopen last closed tab/pane"),
            Line::from("   ctrl-w s/v          split pane horiz / vert"),
            Line::from("   ctrl-= / ctrl--     resize split width / height"),
            Line::from("   ctrl-h/j/k/l        navigate focus (or ctrl-w h/j/k/l)"),
            Line::from("   ctrl-shift-h/j/k/l  move active pane (or ctrl-w H/J/K/L)"),
            Line::from(format!("   {}-t               create new tab", opt_label)),
            Line::from(format!("   {}-h/l             switch to prev / next tab", opt_label)),
            Line::from(format!("   {}-0..9            switch to tab 1-10", opt_label)),
            Line::from("   %                   visit previous tab"),
            Line::from(""),
            Line::from(vec![Span::styled(
                " search",
                Style::default().fg(theme::current().violet).bold(),
            )]),
            Line::from("   ctrl-s              search wikipedia (new tab)"),
            Line::from("   0..9                open search result directly"),
            Line::from("   i                   edit search query in tab"),
            Line::from("   r                   open random article"),
            Line::from("   /                   in-page text search"),
            Line::from("   n/N                 jump to next / prev match"),
            Line::from(""),
            Line::from(vec![Span::styled(
                " custom lists",
                Style::default().fg(theme::current().violet).bold(),
            )]),
            Line::from("   m                   save article to custom list"),
            Line::from("   M                   open saved lists viewer"),
            Line::from("   y                   copy article link or list as markdown"),
            Line::from(""),
            Line::from(vec![Span::styled(
                " visual mode",
                Style::default().fg(theme::current().violet).bold(),
            )]),
            Line::from("   V                   enter / exit visual mode"),
            Line::from("   h/j/k/l             move cursor"),
            Line::from("   w/b/e               next / prev / end of word"),
            Line::from("   0/$                 line start / end"),
            Line::from("   g/G                 jump to top / bottom"),
            Line::from("   v / space           toggle selection anchor"),
            Line::from("   enter               highlight selection"),
            Line::from("   d                   define word under cursor"),
            Line::from("   y                   copy selection"),
        ];

        let longest = left_lines.len().max(right_lines.len());
        let max = longest.saturating_sub(cols[0].height as usize);
        app.modals.help_scroll_max.set(max);
        let scroll = app.modals.help_scroll.min(max) as u16;

        f.render_widget(Paragraph::new(left_lines).scroll((scroll, 0)), cols[0]);
        f.render_widget(Paragraph::new(right_lines).scroll((scroll, 0)), cols[2]);
        if (scroll as usize) < max {
            render_more_indicator(f, area);
        }
    }
}
