mod client;
use client::{Action, Pending};
use rune::{
    AppSpec, Cx, El, ScrollSpec, TextEdit, TextStyle, Tx, col, el, oklch, row, text, tok::motion,
};
use rune_kit::{Button, ButtonVariant, IconButton, IconButtonVariant, Kit, TextInput, shell};

struct Bot {
    id: String,
    name: String,
    draft: TextEdit,
    saved: String,
}

struct State {
    bots: Vec<Bot>,
    selected: usize,
    search: TextEdit,
    name: TextEdit,
    creating: bool,
    details: bool,
    wake: Option<rune::Waker>,
    pending: Option<Pending>,
    failed: bool,
}

impl State {
    fn new() -> Self {
        let mut state = Self {
            bots: vec![],
            selected: 0,
            search: TextEdit::new(""),
            name: TextEdit::new(""),
            creating: false,
            details: false,
            wake: None,
            pending: None,
            failed: false,
        };
        for name in ["Code Reviewer", "Research Assistant", "Inbox Manager"] {
            state.name = TextEdit::new(name);
            state.create();
        }
        state
    }
    fn create(&mut self) {
        let name = self.name.text.trim();
        if name.is_empty() || name.encode_utf16().count() > 40 {
            return;
        }
        if self.wake.is_some() {
            self.send(Action::Create);
            return;
        }
        self.bots.insert(
            0,
            Bot {
                id: format!("local-{}", self.bots.len()),
                name: name.into(),
                draft: TextEdit::new(""),
                saved: String::new(),
            },
        );
        self.selected = 0;
        self.name = TextEdit::new("");
        self.search = TextEdit::new("");
        self.creating = false;
    }
}

fn avatar(bot: &Bot, size: f32) -> El {
    let index = bot.name.bytes().map(usize::from).sum::<usize>();
    let eye = || el().size(3., 3.).radius(2.).fill(oklch(0.97, 0., 0.));
    row()
        .size(size, size)
        .center()
        .radius(size / 2.)
        .fill(oklch(0.72, 0.15, [280., 165., 65., 340., 245.][index % 5]))
        .child(
            row()
                .size(size * 0.65, size * 0.36)
                .radius(size * 0.2)
                .center()
                .gap(4.)
                .fill(oklch(0.22, 0.02, 260.))
                .child(eye())
                .child(eye()),
        )
}

fn sidebar(s: &State, k: &Kit) -> El {
    let c = &k.c;
    let mut side = col()
        .key("sidebar")
        .w(264.)
        .h_full()
        .padding(14.)
        .gap(12.)
        .fill(c.page)
        .child(
            row()
                .w_full()
                .center_y()
                .child(
                    text("Orbit")
                        .font(TextStyle::new(18., 650.))
                        .color(c.text_base)
                        .grow(1.),
                )
                .child(
                    Button::new(if s.creating { "Cancel" } else { "+ New bot" })
                        .variant(ButtonVariant::GhostMuted)
                        .on_press(|s: &mut State| s.creating = !s.creating)
                        .build(k)
                        .key("new-bot"),
                ),
        );
    if s.creating {
        side = side
            .child(
                TextInput::new(&s.name)
                    .label("Bot name")
                    .placeholder("Bot name")
                    .width(None)
                    .on_edit(|s: &mut State| &mut s.name)
                    .on_submit(|s: &mut State, _: &mut Tx| s.create())
                    .build(k)
                    .key("name"),
            )
            .child(
                Button::new("Create bot")
                    .variant(ButtonVariant::Contrast)
                    .disabled(
                        s.name.text.trim().is_empty()
                            || s.name.text.trim().encode_utf16().count() > 40,
                    )
                    .on_press(State::create)
                    .build(k)
                    .key("create"),
            );
    }
    side = side.child(
        TextInput::new(&s.search)
            .label("Search bots")
            .placeholder("Search bots")
            .width(None)
            .on_edit(|s: &mut State| &mut s.search)
            .build(k)
            .key("search"),
    );
    let query = s.search.text.to_lowercase();
    let mut list = col().key("bots").w_full().gap(4.);
    let mut found = false;
    for (i, b) in s.bots.iter().enumerate() {
        if !b.name.to_lowercase().contains(&query) {
            continue;
        }
        found = true;
        let mut label = col().min_w(0.).grow(1.).gap(3.).child(
            text(b.name.clone())
                .font(k.ty.ui_medium)
                .color(c.text_base)
                .ellipsis("…"),
        );
        if !b.draft.text.is_empty() {
            label = label.child(
                text(b.draft.text.clone())
                    .key("preview")
                    .font(k.ty.small)
                    .color(c.text_muted)
                    .ellipsis("…"),
            );
        }
        list = list.child(
            row()
                .key(format!("bot-{}", b.id))
                .w_full()
                .h(50.)
                .padding(9.)
                .center_y()
                .gap(10.)
                .radius(12.)
                .fill(if s.selected == i {
                    c.surface_base
                } else {
                    c.page
                })
                .label(b.name.clone())
                .on_press(move |s: &mut State| s.selected = i)
                .child(avatar(b, 30.))
                .child(label)
                .hover_fill(c.hover)
                .focus_ring(2., -2., c.border_focus)
                .motion(motion::SNAPPY),
        );
    }
    if !found {
        list = list.child(text("No matching bots").color(c.text_muted).font(k.ty.body));
    }
    side.child(
        list.scroll(ScrollSpec {
            stick_bottom: false,
        })
        .shrink()
        .min_h(0.),
    )
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Kit::neutral(cx.system_dark());
    let c = &k.c;
    if s.bots.is_empty() {
        let mut loading = col()
            .w_full()
            .h_full()
            .center()
            .gap(16.)
            .fill(c.bg_base)
            .child(
                text(if s.failed {
                    "Start the Orbit daemon with bun run daemon."
                } else {
                    "Opening Orbit…"
                })
                .color(c.text_base),
            );
        if s.failed {
            loading = loading.child(
                Button::new("Reconnect")
                    .on_press(|s: &mut State| s.send(Action::Load))
                    .build(&k)
                    .key("retry"),
            );
        }
        return loading;
    }
    let b = &s.bots[s.selected];
    let line = || el().w(1.).h_full().fill(c.border_muted);
    let bar = row()
        .key("header")
        .w_full()
        .h(60.)
        .px(18.)
        .gap(10.)
        .center_y()
        .child(avatar(b, 28.))
        .child(
            text(b.name.clone())
                .font(k.ty.ui_medium)
                .color(c.text_base)
                .grow(1.)
                .min_w(0.)
                .ellipsis("…"),
        )
        .child(
            IconButton::new(&shell::INSPECTOR)
                .label(if s.details {
                    "Hide bot details"
                } else {
                    "Show bot details"
                })
                .variant(IconButtonVariant::Ghost)
                .on_press(|s: &mut State| s.details = !s.details)
                .build(&k)
                .key("details-toggle"),
        );
    let editor = TextInput::new(&b.draft)
        .label("Message draft")
        .placeholder("Write a draft…")
        .width(None)
        .on_edit(|s: &mut State| &mut s.bots[s.selected].draft)
        .build(&k)
        .key(format!("draft-{}", b.id));
    let chat = col()
        .key("chat")
        .motion(motion::SNAPPY)
        .grow(1.)
        .min_w(0.)
        .h_full()
        .fill(c.bg_base)
        .child(bar)
        .child(el().h(1.).w_full().fill(c.border_muted))
        .child(
            col()
                .grow(1.)
                .w_full()
                .center()
                .gap(12.)
                .child(avatar(b, 62.).key(format!("hero-{}", b.id)))
                .child(
                    text(b.name.clone())
                        .max_w(340.)
                        .ellipsis("…")
                        .font(TextStyle::new(22., 600.))
                        .color(c.text_base),
                )
                .child(
                    text("Draft a message now. Sending requires a model.")
                        .font(k.ty.body)
                        .color(c.text_muted),
                ),
        )
        .child(
            col()
                .w_full()
                .padding(24.)
                .gap(8.)
                .child(
                    row()
                        .w_full()
                        .gap(10.)
                        .center_y()
                        .child(col().grow(1.).min_w(0.).child(editor))
                        .child(
                            Button::new("Save draft")
                                .variant(ButtonVariant::Contrast)
                                .disabled(
                                    s.pending.is_some()
                                        || b.draft.text == b.saved
                                        || b.draft.text.encode_utf16().count() > 2000,
                                )
                                .on_press(|s: &mut State| {
                                    if s.wake.is_some() {
                                        s.send(Action::Save)
                                    } else {
                                        let bot = &mut s.bots[s.selected];
                                        bot.saved = bot.draft.text.clone();
                                    }
                                })
                                .build(&k)
                                .key("save"),
                        ),
                )
                .child(
                    text(if s.failed {
                        "Couldn’t sync. Check the daemon and retry."
                    } else if s.pending.is_some() {
                        "Syncing…"
                    } else if s.wake.is_none() {
                        "Preview only"
                    } else if b.draft.text.encode_utf16().count() > 2000 {
                        "Draft is too long"
                    } else if b.draft.text != b.saved {
                        "Unsaved draft"
                    } else if b.saved.is_empty() {
                        ""
                    } else {
                        "Saved locally"
                    })
                    .font(k.ty.small)
                    .color(c.text_muted),
                ),
        );
    let mut root = row()
        .w_full()
        .h_full()
        .fill(c.page)
        .child(sidebar(s, &k))
        .child(line().key("sidebar-divider"))
        .child(chat);
    if s.details {
        let mut panel = col()
            .key("details")
            .motion(motion::SNAPPY)
            .w(222.)
            .padding(18.)
            .gap(20.)
            .child(text("Bot details").font(k.ty.ui_medium).color(c.text_base));
        for (title, value) in [
            ("Model", "Not connected"),
            ("Computer", "Not configured"),
            ("Routines", "No routines yet"),
        ] {
            panel = panel.child(
                col()
                    .gap(6.)
                    .child(el().h(1.).w_full().fill(c.border_muted))
                    .child(text(title).font(k.ty.ui_medium).color(c.text_base))
                    .child(text(value).font(k.ty.small).color(c.text_muted)),
            );
        }
        root = root.child(line().key("details-divider")).child(panel);
    }
    root
}

fn spec() -> AppSpec<State> {
    AppSpec::<State> {
        setup: Some(|s, wake| {
            if std::env::var("ORBIT_PREVIEW").as_deref() != Ok("1") {
                s.bots.clear();
                s.wake = Some(wake);
                s.send(Action::Load);
            }
        }),
        poll: Some(|s, _, _| s.receive()),
        min_size: Some((890., 480.)),
        scenes: &[
            ("new", |s| s.creating = true),
            ("details", |s| s.details = true),
        ],
        ..AppSpec::new("Orbit", (1080., 680.), State::new, view)
    }
}
fn main() {
    rune::prewarm_gpu();
    rune::App::new(spec()).run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    fn tap(rt: &mut Runtime<State>, key: &str) {
        let (x, y) = rt.find(key).expect("visible control");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..30 {
            rt.frame(1. / 60.);
        }
    }

    #[test]
    fn switch_bots_and_toggle_details() {
        let mut rt = Runtime::new(State::new(), view, (1080., 680.), Env::new(false, 2.));
        rt.frame(0.);
        tap(&mut rt, "bot-local-1");
        assert_eq!(rt.state.selected, 1);
        let before = rt.state.details;
        tap(&mut rt, "details-toggle");
        assert_ne!(rt.state.details, before);
    }
}
