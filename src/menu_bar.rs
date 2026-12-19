//! In-window menu bar. Built from gpui-kit components so it looks and behaves the same on
//! every platform (no native OS menu).

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::h_flex;
use gpui_kit::component::input::{
    Copy, Cut, Delete, Paste, Replace, Search, SelectAll, TextareaState, Undo,
};
use gpui_kit::component::menu::DropdownMenu as _;
use gpui_kit::*;

use crate::actions::{
    ChooseFont, ExitApp, FindNext, FindPrevious, GoToLine, InsertDateTime, NewFile, OpenFile,
    SaveFile, SaveFileAs, ShowAbout, ToggleStatusBar, ToggleWordWrap,
};
use crate::preferences::Preferences;

pub fn menu_bar(
    editor: &Entity<TextareaState>,
    preferences: &Preferences,
    cx: &App,
) -> impl IntoElement {
    h_flex()
        .flex_none()
        .gap_0p5()
        .px_1()
        .py_0p5()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(file_menu(editor, cx))
        .child(edit_menu(editor, cx))
        .child(format_menu(editor, preferences.word_wrap(), cx))
        .child(view_menu(editor, preferences.show_status_bar(), cx))
        .child(help_menu(editor, cx))
}

fn help_menu(editor: &Entity<TextareaState>, cx: &App) -> impl IntoElement {
    let action_context = editor.read(cx).focus_handle(cx);
    Button::new("menu-help")
        .ghost()
        .small()
        .label("Help")
        .dropdown_menu(move |menu, _, _| {
            menu.accessibility_label("Help")
                .action_context(action_context.clone())
                .menu("About Rustepad", Box::new(ShowAbout))
        })
}

fn format_menu(editor: &Entity<TextareaState>, word_wrap: bool, cx: &App) -> impl IntoElement {
    let action_context = editor.read(cx).focus_handle(cx);
    Button::new("menu-format")
        .ghost()
        .small()
        .label("Format")
        .dropdown_menu(move |menu, _, _| {
            menu.accessibility_label("Format")
                .action_context(action_context.clone())
                .menu_with_check("Word Wrap", word_wrap, Box::new(ToggleWordWrap))
                .menu("Font…", Box::new(ChooseFont))
        })
}

fn view_menu(editor: &Entity<TextareaState>, status_bar: bool, cx: &App) -> impl IntoElement {
    let action_context = editor.read(cx).focus_handle(cx);
    Button::new("menu-view")
        .ghost()
        .small()
        .label("View")
        .dropdown_menu(move |menu, _, _| {
            menu.accessibility_label("View")
                .action_context(action_context.clone())
                .menu_with_check("Status Bar", status_bar, Box::new(ToggleStatusBar))
        })
}

fn file_menu(editor: &Entity<TextareaState>, cx: &App) -> impl IntoElement {
    let action_context = editor.read(cx).focus_handle(cx);
    Button::new("menu-file")
        .ghost()
        .small()
        .label("File")
        .dropdown_menu(move |menu, _, _| {
            menu.accessibility_label("File")
                .action_context(action_context.clone())
                .menu("New", Box::new(NewFile))
                .menu("Open…", Box::new(OpenFile))
                .menu("Save", Box::new(SaveFile))
                .menu("Save As…", Box::new(SaveFileAs))
                .separator()
                .menu("Exit", Box::new(ExitApp))
        })
}

/// Cut, Copy and Delete are disabled without a selection, as in Notepad. The menu is built when
/// it opens, so the selection is read at that moment.
fn edit_menu(editor: &Entity<TextareaState>, cx: &App) -> impl IntoElement {
    let editor = editor.clone();
    let action_context = editor.read(cx).focus_handle(cx);
    Button::new("menu-edit")
        .ghost()
        .small()
        .label("Edit")
        .dropdown_menu(move |menu, _, cx| {
            let has_selection = !editor.read(cx).selected_range().is_empty();
            menu.accessibility_label("Edit")
                .action_context(action_context.clone())
                .menu("Undo", Box::new(Undo))
                .separator()
                .menu_with_enable("Cut", Box::new(Cut), has_selection)
                .menu_with_enable("Copy", Box::new(Copy), has_selection)
                .menu("Paste", Box::new(Paste))
                .menu_with_enable("Delete", Box::new(Delete), has_selection)
                .separator()
                .menu("Find…", Box::new(Search))
                .menu("Find Next", Box::new(FindNext))
                .menu("Find Previous", Box::new(FindPrevious))
                .menu("Replace…", Box::new(Replace))
                .menu("Go To Line…", Box::new(GoToLine))
                .separator()
                .menu("Select All", Box::new(SelectAll))
                .menu("Time/Date", Box::new(InsertDateTime))
        })
}
