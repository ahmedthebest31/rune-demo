//! A small dark-mode login screen built to be checked with a screen reader.
//!
//! `cargo run -p a11y-demo` opens the window.
//! `cargo run -p a11y-demo -- --snap demo.png` renders it headless.
//! `cargo run -p a11y-demo -- --tree tree.json` dumps the element and a11y trees.
//!
//! Nothing here talks to a network or stores anything: the sign-in check is
//! `ahmed` / `ahmed`, kept in memory only.

#![forbid(unsafe_code)]

use rune::tok::{self, radius, type_};
use rune::{
    AppSpec, Color, Cx, El, LiveRegion, TextEdit, Tx, col, el, hairline, row, text, text_input,
};

const USER: &str = "ahmed";
const PASS: &str = "ahmed";

pub struct State {
    pub username: TextEdit,
    pub password: TextEdit,
    pub error: Option<String>,
    pub signed_in: bool,
    pub status: String,
    pub attempts: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            username: TextEdit::default(),
            password: TextEdit::new(String::new()).secure(),
            error: None,
            signed_in: false,
            status: "Not signed in. Username and password are both ahmed.".into(),
            attempts: 0,
        }
    }
}

impl State {
    fn sign_in(&mut self, tx: &mut Tx) {
        let user = self.username.text.trim().to_owned();
        let pass = self.password.text.clone();
        self.attempts += 1;

        if user == USER && pass == PASS {
            self.error = None;
            self.signed_in = true;
            let msg = "Signed in. Welcome back, Ahmed.";
            self.status = msg.into();
            tx.announce(msg, LiveRegion::Polite);
            tx.focus("welcome", true);
            return;
        }

        let msg = if user.is_empty() || pass.is_empty() {
            "Sign in failed. Fill in both the username and the password."
        } else {
            "Sign in failed. Wrong username or password."
        };
        self.error = Some(msg.into());
        self.signed_in = false;
        self.status = format!("Attempt {} failed.", self.attempts);
        tx.announce(msg, LiveRegion::Assertive);
        tx.focus("username", true);
    }

    fn reset(&mut self, tx: &mut Tx) {
        self.username.replace_text("");
        self.password.replace_text("");
        self.error = None;
        self.signed_in = false;
        self.attempts = 0;
        let msg = "Cleared. The form is empty and the username field is focused.";
        self.status = msg.into();
        tx.announce(msg, LiveRegion::Polite);
        tx.focus("username", true);
    }

    fn nav(&mut self, name: &str, tx: &mut Tx) {
        let msg = format!("{name} is not part of this demo.");
        self.status.clone_from(&msg);
        tx.announce(msg, LiveRegion::Polite);
    }
}

fn field_label(key: &str, label: &str, t: tok::Theme) -> El {
    text(label.to_owned())
        .key(key)
        .font(type_::LABEL)
        .color(t.text_secondary)
}

fn action_button(key: &str, label: &str, primary: bool, t: tok::Theme, accent: Color) -> El {
    let fill = if primary { accent } else { t.card };
    let ink = if primary { Color::BLACK } else { t.text };
    el()
        .key(key)
        .role("button")
        .focusable(true)
        .h(38.0)
        .px(18.0)
        .center()
        .radius(radius::SM)
        .fill(fill)
        .border(1.0, if primary { accent } else { t.card_border })
        .focus_border(if primary { Color::WHITE } else { accent })
        .hover_fill(if primary { accent.alpha(0.88) } else { t.hover })
        .press_fill(if primary { accent.alpha(0.75) } else { t.press })
        .child(text(label).font(type_::BODY).color(ink))
}

fn nav_item(key: &str, label: &str, t: tok::Theme, accent: Color) -> El {
    let name = label.to_owned();
    row()
        .key(key)
        .role("link")
        .focusable(true)
        .px(10.0)
        .py(6.0)
        .radius(radius::SM)
        .hover_fill(t.hover)
        .press_fill(t.press)
        .focus_border(accent)
        .child(text(label).font(type_::BODY).color(accent))
        .on_press(move |s: &mut State, tx: &mut Tx| s.nav(&name, tx))
}

pub fn view(s: &State, _cx: &mut Cx<State>) -> El {
    let t = tok::theme(true);
    let accent = tok::accent(0, true);

    let mut username_field = text_input(&s.username, type_::BODY)
        .key("username")
        .role("text-input")
        .label("Username")
        .placeholder("Username", t.text_secondary)
        .color(t.text)
        .single_line()
        .w_full()
        .h(38.0)
        .px(10.0)
        .radius(radius::SM)
        .fill(t.card)
        .border(1.0, t.card_border)
        .focus_border(accent)
        .on_edit(|s: &mut State| &mut s.username)
        .on_submit(|s: &mut State, tx: &mut Tx| s.sign_in(tx));
    if s.error.is_some() {
        username_field = username_field.invalid(true).described_by("error");
    }

    let mut password_field = text_input(&s.password, type_::BODY)
        .key("password")
        .label("Password")
        .placeholder("Password", t.text_secondary)
        .color(t.text)
        .secure()
        .single_line()
        .w_full()
        .h(38.0)
        .px(10.0)
        .radius(radius::SM)
        .fill(t.card)
        .border(1.0, t.card_border)
        .focus_border(accent)
        .on_edit(|s: &mut State| &mut s.password)
        .on_submit(|s: &mut State, tx: &mut Tx| s.sign_in(tx));
    if s.error.is_some() {
        password_field = password_field.invalid(true).described_by("error");
    }

    let mut form = col()
        .key("signin-form")
        .role("form")
        .label("Sign in")
        .w_full()
        .gap(8.0)
        .padding(18.0)
        .radius(radius::LG)
        .fill(t.card)
        .border(1.0, t.card_border)
        .child(field_label("username-label", "Username", t))
        .child(username_field)
        .child(field_label("password-label", "Password", t))
        .child(password_field);

    if let Some(err) = &s.error {
        form = form.child(
            text(err.clone())
                .key("error")
                .role("alert")
                .font(type_::BODY)
                .color(Color { r: 1.0, g: 0.45, b: 0.42, a: 1.0 })
                .w_full()
                .wrap(),
        );
    }

    form = form.child(
        row()
            .key("actions")
            .w_full()
            .gap(8.0)
            .child(
                action_button("sign-in", "Sign in", true, t, accent)
                    .on_press(|s: &mut State, tx: &mut Tx| s.sign_in(tx)),
            )
            .child(
                action_button("reset", "Reset", false, t, accent)
                    .on_press(|s: &mut State, tx: &mut Tx| s.reset(tx)),
            ),
    );

    let mut nav = col()
        .key("nav-list")
        .role("list")
        .label("Sections")
        .gap(2.0);
    for (key, label) in [
        ("nav-home", "Home"),
        ("nav-settings", "Settings"),
        ("nav-help", "Help"),
    ] {
        nav = nav.child(nav_item(key, label, t, accent));
    }

    let mut body = col()
        .key("root")
        .w_full()
        .h_full()
        .padding(24.0)
        .gap(14.0)
        .fill(t.bg)
        .child(
            text("Rune Login Demo")
                .key("heading")
                .role("heading")
                .level(1)
                .font(type_::TITLE)
                .color(t.text),
        )
        .child(
            text("A dark-mode native app. Username and password are both ahmed.")
                .font(type_::BODY)
                .color(t.text_secondary)
                .w_full()
                .wrap(),
        );

    if s.signed_in {
        body = body.child(
            col()
                .key("welcome")
                .role("region")
                .label("Welcome")
                .w_full()
                .gap(4.0)
                .padding(14.0)
                .radius(radius::SM)
                .fill(t.card)
                .border(1.0, accent)
                .child(
                    text("Welcome back, Ahmed")
                        .key("welcome-heading")
                        .role("heading")
                        .level(2)
                        .font(type_::TITLE)
                        .color(t.text),
                )
                .child(
                    text("You are signed in. This screen has no backend and stores nothing.")
                        .font(type_::BODY)
                        .color(t.text_secondary)
                        .w_full()
                        .wrap(),
                ),
        );
    }

    body = body
        .child(form)
        .child(
            col()
                .key("nav")
                .role("navigation")
                .label("Sections")
                .w_full()
                .gap(2.0)
                .child(nav),
        )
        .child(hairline(t.separator).w_full())
        .child(
            text(s.status.clone())
                .key("status")
                .role("status")
                .font(type_::BODY)
                .color(t.text_secondary)
                .w_full()
                .wrap(),
        );

    body
}

fn scene_signed_in(s: &mut State) {
    s.username.replace_text(USER);
    s.password.replace_text(PASS);
    s.signed_in = true;
    s.status = "Signed in. Welcome back, Ahmed.".into();
}

fn scene_error(s: &mut State) {
    s.username.replace_text("ahmed");
    s.password.replace_text("wrong");
    s.attempts = 1;
    s.error = Some("Sign in failed. Wrong username or password.".into());
    s.status = "Attempt 1 failed.".into();
}

pub fn spec() -> AppSpec<State> {
    AppSpec {
        scenes: &[("signed-in", scene_signed_in), ("error", scene_error)],
        ..AppSpec::new("Rune Login Demo", (620.0, 560.0), State::default, view)
    }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(start))]
pub fn start() {
    rune::App::new(spec()).run();
}

// The JNI entry point the Android host activity calls.
#[cfg(target_os = "android")]
rune::android_main!(start);
