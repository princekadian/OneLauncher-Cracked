use freya::prelude::*;
use freya::query::{MutationStateData, UseMutation};

use crate::components::{Button, Icon, IconType, OverlayPopup, TextInput};
use crate::hooks::{AddOfflineAccountKeys, AddOfflineAccountMutation, use_add_offline_account};
use crate::i18n::t;
use crate::theme::{colors, rounded, text_size};
use crate::ui::border_all_color;

#[derive(Clone, Copy)]
pub struct OfflineLogin {
    add: UseMutation<AddOfflineAccountMutation>,
    username: State<String>,
    show: State<bool>,
    closing: State<bool>,
}

impl OfflineLogin {
    pub fn open(&self) {
        let mut show = self.show;
        show.set(true);
    }

    pub fn popup(&self) -> Option<impl IntoElement> {
        let handle = *self;
        self.show.read().then(move || {
            let name = handle.username.read().trim().to_string();
            let uuid_preview =
                (!name.is_empty()).then(|| oneclient_auth::offline_uuid(&name).to_string());
            let error = match &*handle.add.read().state() {
                MutationStateData::Settled { res: Err(err), .. }
                | MutationStateData::Loading {
                    res: Some(Err(err)),
                } => Some(err.to_string()),
                _ => None,
            };
            offline_dialog(handle, uuid_preview, error)
        })
    }

    fn confirm(&self) {
        let name = self.username.peek().trim().to_string();
        if name.is_empty() {
            return;
        }
        self.add.mutate(AddOfflineAccountKeys { username: name });
        let mut closing = self.closing;
        closing.set(true);
    }

    fn close(&self) {
        let mut show = self.show;
        show.set(false);
    }
}

pub fn use_offline_login() -> OfflineLogin {
    let add = use_add_offline_account();
    let mut username = use_state(String::new);
    let mut show = use_state(|| false);
    let mut closing = use_state(|| false);

    use_side_effect(move || {
        if !*closing.read() {
            return;
        }
        match &*add.read().state() {
            MutationStateData::Settled { res: Ok(_), .. } => {
                closing.set(false);
                show.set(false);
                username.set(String::new());
            }
            MutationStateData::Settled { res: Err(_), .. } => {
                closing.set(false);
            }
            _ => {}
        }
    });

    OfflineLogin {
        add,
        username,
        show,
        closing,
    }
}

fn offline_dialog(
    handle: OfflineLogin,
    uuid_preview: Option<String>,
    error: Option<String>,
) -> impl IntoElement {
    OverlayPopup::new()
        .on_close(move |()| handle.close())
        .child(
            rect()
                .width(Size::window_percent(100.))
                .height(Size::window_percent(100.))
                .center()
                .child(
                    rect()
                        .vertical()
                        .width(Size::px(380.))
                        .max_width(Size::window_percent(90.))
                        .spacing(16.)
                        .padding(Gaps::new_all(20.))
                        .corner_radius(rounded(16.))
                        .background(colors::page_elevated())
                        .border(border_all_color(1., colors::component_border()))
                        .child(
                            label()
                                .text(t("oneclient.settings.accounts.offline.title"))
                                .font_size(text_size(18.))
                                .font_weight(FontWeight::SEMI_BOLD)
                                .color(colors::fg_primary()),
                        )
                        .child(
                            rect()
                                .vertical()
                                .width(Size::fill())
                                .spacing(6.)
                                .child(field_label(t(
                                    "oneclient.settings.accounts.offline.username",
                                )))
                                .child(TextInput::new(handle.username).placeholder(t(
                                    "oneclient.settings.accounts.offline.username_placeholder",
                                ))),
                        )
                        .child(
                            rect()
                                .vertical()
                                .width(Size::fill())
                                .spacing(6.)
                                .child(field_label("UUID"))
                                .child(
                                    label()
                                        .text(uuid_preview.unwrap_or_else(|| "-".to_string()))
                                        .font_size(text_size(12.))
                                        .color(colors::fg_secondary()),
                                ),
                        )
                        .map(error, |el, msg| {
                            el.child(hint_line(IconType::AlertTriangle, msg, colors::danger()))
                        })
                        .child(
                            rect()
                                .horizontal()
                                .width(Size::fill())
                                .main_align(Alignment::End)
                                .spacing(8.)
                                .child(
                                    Button::new()
                                        .ghost()
                                        .on_press(move |_| handle.close())
                                        .text(t("oneclient.common.cancel")),
                                )
                                .child(
                                    Button::new()
                                        .primary()
                                        .on_press(move |_| handle.confirm())
                                        .child(Icon::new(IconType::Plus).size(16.))
                                        .text(t("oneclient.settings.accounts.offline.confirm")),
                                ),
                        ),
                ),
        )
        .into_element()
}

fn field_label(text: &str) -> impl IntoElement {
    label()
        .text(text.to_string())
        .font_size(text_size(11.))
        .font_weight(FontWeight::MEDIUM)
        .color(colors::fg_secondary())
        .into_element()
}

/// Sits in whatever is left of the hero beside the model so the text must wrap
pub(crate) fn hint_line(icon: IconType, text: String, color: Color) -> impl IntoElement {
    rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .spacing(6.)
        .child(Icon::new(icon).size(13.).color(color))
        .child(
            label()
                .text(text)
                .font_size(text_size(12.))
                .width(Size::flex(1.0))
                .color(color),
        )
        .into_element()
}
