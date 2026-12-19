//! Format ▸ Font dialog: pick an installed font family and a size.

use std::rc::Rc;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::IndexPath;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::combobox::{Combobox, ComboboxEvent, ComboboxState};
use gpui_kit::component::dialog::DialogFooter;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::v_flex;
use gpui_kit::*;

use crate::preferences::{self, DEFAULT_FONT_SIZE};

/// First entry of the list: keep the theme's font.
const DEFAULT_FAMILY: &str = "Default";

type FamilyList = SearchableVec<SharedString>;

/// Font families installed on the system.
fn installed_families(cx: &App) -> Vec<String> {
    #[cfg(test)]
    if let Some(families) = tests_support::families() {
        return families;
    }
    cx.text_system().all_font_names()
}

/// What the user picked. `family: None` means the theme's font.
pub struct FontChoice {
    pub family: Option<String>,
    pub size: f32,
}

type Apply = Rc<dyn Fn(FontChoice, &mut Window, &mut App)>;

struct FontPicker {
    family: Entity<ComboboxState<FamilyList>>,
    selected_family: SharedString,
    size: Entity<InputState>,
    error: Option<SharedString>,
    apply: Apply,
    _subscription: Subscription,
}

impl FontPicker {
    fn new(
        current_family: Option<&str>,
        current_size: Option<f32>,
        apply: Apply,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut families = installed_families(cx);
        families.sort_unstable_by_key(|name| name.to_lowercase());
        families.dedup();
        let selected_index = current_family
            .and_then(|current| families.iter().position(|name| name == current))
            .map_or(0, |position| position + 1);
        let items: Vec<SharedString> = std::iter::once(SharedString::from(DEFAULT_FAMILY))
            .chain(families.into_iter().map(SharedString::from))
            .collect();
        let selected_family = items[selected_index].clone();

        let family = cx.new(|cx| {
            ComboboxState::new(
                SearchableVec::new(items),
                vec![IndexPath::new(selected_index)],
                window,
                cx,
            )
            .searchable(true)
        });
        let subscription = cx.subscribe(
            &family,
            |this: &mut Self, _, event: &ComboboxEvent<FamilyList>, _| {
                if let ComboboxEvent::Change(values) = event
                    && let Some(value) = values.first()
                {
                    this.selected_family = value.clone();
                }
            },
        );
        let size = cx.new(|cx| {
            let mut state = InputState::new(window, cx).placeholder("Size");
            let shown = current_size.unwrap_or(DEFAULT_FONT_SIZE);
            state.set_value(format!("{shown}"), window, cx);
            state
        });

        Self {
            family,
            selected_family,
            size,
            error: None,
            apply,
            _subscription: subscription,
        }
    }

    /// Apply the choice. Returns whether the dialog may close.
    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        match preferences::parse_font_size(&self.size.read(cx).value()) {
            Ok(size) => {
                let family = (self.selected_family.as_ref() != DEFAULT_FAMILY)
                    .then(|| self.selected_family.to_string());
                (self.apply)(FontChoice { family, size }, window, cx);
                true
            }
            Err(error) => {
                self.error = Some(error.to_string().into());
                cx.notify();
                false
            }
        }
    }
}

impl Render for FontPicker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_3()
            .child(
                v_flex().gap_1().child(div().text_sm().child("Font")).child(
                    Combobox::new(&self.family)
                        .placeholder("Font")
                        .search_placeholder("Search fonts")
                        .w_full(),
                ),
            )
            .child(
                v_flex()
                    .gap_1()
                    .child(div().text_sm().child("Size"))
                    .child(Input::new(&self.size)),
            )
            .children(
                self.error
                    .clone()
                    .map(|error| div().text_sm().text_color(cx.theme().danger).child(error)),
            )
    }
}

pub fn open(
    current_family: Option<String>,
    current_size: Option<f32>,
    apply: impl Fn(FontChoice, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let apply: Apply = Rc::new(apply);
    let content = cx.new(|cx| {
        FontPicker::new(
            current_family.as_deref(),
            current_size,
            apply.clone(),
            window,
            cx,
        )
    });
    window.open_dialog(cx, move |dialog, _, _| {
        let button_view = content.clone();
        let enter_view = content.clone();
        dialog
            .title("Font")
            .child(content.clone())
            .on_ok(move |_, window, cx| confirm(&enter_view, window, cx))
            .footer(
                DialogFooter::new()
                    .child(
                        Button::new("font-cancel")
                            .label("Cancel")
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(Button::new("font-ok").primary().label("OK").on_click(
                        move |_, window, cx| {
                            if confirm(&button_view, window, cx) {
                                window.close_dialog(cx);
                            }
                        },
                    )),
            )
    });
}

fn confirm(view: &Entity<FontPicker>, window: &mut Window, cx: &mut App) -> bool {
    view.update(cx, |this, cx| this.submit(window, cx))
}

/// The headless test platform has no fonts, so UI tests supply a fixed list.
#[cfg(test)]
pub(crate) mod tests_support {
    use std::cell::RefCell;

    thread_local! {
        static FAMILIES: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
    }

    pub(crate) fn set_families(families: &[&str]) {
        FAMILIES.with(|cell| {
            *cell.borrow_mut() = Some(families.iter().map(|name| name.to_string()).collect());
        });
    }

    pub(super) fn families() -> Option<Vec<String>> {
        FAMILIES.with(|cell| cell.borrow().clone())
    }
}
