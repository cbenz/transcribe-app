//! The shell, ported from `gpui-kit`: a dock with the document panel in it, a command palette,
//! and commands that are GPUI `Action`s bound from a keymap file.
//!
//! This is the half of #14
//! that could flip the verdict: egui's arm has a fixed `SidePanel` and a hand-rolled palette, so
//! if the dock, the palette and the keymap come off the shelf here, that is what the pre-1.0 pin
//! buys. The layout is persisted to a JSON file and reloaded at startup, because a screenshot of
//! a dock answers nothing.

use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::base::dock::{Panel as BasePanel, PanelEvent};
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _,
    button::Button,
    command::{Command, CommandItem, CommandState},
    dock::{
        DockArea, DockAreaState, DockEvent, DockPlacement, DockSkin, Panel, panel_handle,
        register_panel,
    },
    input::{Input, InputEvent, InputState},
    switch::Switch,
};
use gpui_kit::*;

use crate::layout;
use crate::marks::Target;
use crate::view::{PanelOff, PanelRight, SwitchRow, TogglePalette, WaveformView};

/// Where the spike writes. Everything lives inside the crate — `crates/toolkit-spike-gpui/.spike/`
/// — because a throwaway spike must not leave anything behind in `~/.config` or `~/.local/state`
/// for the next person to wonder about, and because deleting the crate should be enough.
///
/// Two env vars for the runs that need to start from nothing, or to look at a saved layout without
/// disturbing the default one:
///
/// - `TOOLKIT_SPIKE_CONFIG_DIR`, holding `keymap.json`
/// - `TOOLKIT_SPIKE_STATE_DIR`, holding `dock.json`
///
/// A `CARGO_MANIFEST_DIR` baked in at compile time rather than a search from the executable: this
/// binary is only ever run from its own tree.
fn spike_dir(override_var: &str, file: &str) -> PathBuf {
    let base = std::env::var_os(override_var)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".spike"));
    let _ = std::fs::create_dir_all(&base);
    base.join(file)
}

/// The dock layout: window state, not a document, and thrown away with the crate.
fn layout_path() -> PathBuf {
    spike_dir("TOOLKIT_SPIKE_STATE_DIR", "dock.json")
}

/// The keymap: #5 settled a settings file holding *overrides only*; this file is the
/// spike's answer to "does that survive?" — it holds the bindings, and the names in it are GPUI
/// action names.
fn keymap_path() -> PathBuf {
    spike_dir("TOOLKIT_SPIKE_CONFIG_DIR", "keymap.json")
}

const DEFAULT_KEYMAP: &str = r#"{
  "f": "waveform::Fit",
  "z": "waveform::ZoomSelection",
  "i": "waveform::Isolate",
  "space": "waveform::TogglePlayhead",
  "t": "waveform::NextTheme",
  "=": "waveform::ZoomIn",
  "-": "waveform::ZoomOut",
  "left": "waveform::SeekBack",
  "right": "waveform::SeekForward",
  "secondary-k": "waveform::TogglePalette",
  "secondary-2": "waveform::PanelRight",
  "secondary-0": "waveform::PanelOff",
  "delete": "waveform::DeleteMark",
  "secondary-z": "waveform::Undo",
  "secondary-shift-z": "waveform::Redo",
  "secondary-tab": "waveform::CycleLayer",
  "secondary-shift-tab": "waveform::CycleLayerBack"
}
"#;

/// `KeyBinding::new` takes an action *value*, so a JSON file naming actions needs a table on this
/// side. That table is what GPUI's own keymap loader keeps in its action registry; writing it by
/// hand here is the finding, not a shortcut — #5's command table does not disappear, it
/// becomes the action enum.
fn bind_action(cx: &mut App, keystroke: &str, action: &str) {
    use crate::view::{
        CycleLayer, CycleLayerBack, DeleteMark, Fit, Isolate, NextTheme, PanelOff, PanelRight,
        Redo, SeekBack, SeekForward, TogglePlayhead, Undo, ZoomIn, ZoomOut, ZoomSelection,
    };

    // `KeyBinding::load` is the dynamic entry point: it takes a `Box<dyn Action>` and resolves
    // `secondary-` against the host OS, which is what a file-driven keymap needs. What it does
    // *not* do is turn a name into an action — that resolution is GPUI's action registry, and a
    // spike with twelve commands writes it by hand instead of registering them. This match is the
    // cost #5's command table pays for moving to `Action`.
    let predicate = Rc::new(KeyBindingContextPredicate::parse("waveform").expect("a literal context"));
    let bind = |action: Box<dyn Action>, cx: &mut App| {
        match KeyBinding::load(keystroke, action, Some(predicate.clone()), false, None, cx) {
            Ok(binding) => cx.bind_keys([binding]),
            Err(error) => eprintln!("keymap: {keystroke}: {error}"),
        }
    };
    match action {
        "waveform::Fit" => bind(Box::new(Fit), cx),
        "waveform::ZoomSelection" => bind(Box::new(ZoomSelection), cx),
        "waveform::Isolate" => bind(Box::new(Isolate), cx),
        "waveform::TogglePlayhead" => bind(Box::new(TogglePlayhead), cx),
        "waveform::NextTheme" => bind(Box::new(NextTheme), cx),
        "waveform::ZoomIn" => bind(Box::new(ZoomIn), cx),
        "waveform::ZoomOut" => bind(Box::new(ZoomOut), cx),
        "waveform::SeekBack" => bind(Box::new(SeekBack), cx),
        "waveform::SeekForward" => bind(Box::new(SeekForward), cx),
        "waveform::TogglePalette" => bind(Box::new(TogglePalette), cx),
        "waveform::PanelRight" => bind(Box::new(PanelRight), cx),
        "waveform::PanelOff" => bind(Box::new(PanelOff), cx),
        "waveform::DeleteMark" => bind(Box::new(DeleteMark), cx),
        "waveform::Undo" => bind(Box::new(Undo), cx),
        "waveform::Redo" => bind(Box::new(Redo), cx),
        "waveform::CycleLayer" => bind(Box::new(CycleLayer), cx),
        "waveform::CycleLayerBack" => bind(Box::new(CycleLayerBack), cx),
        other => eprintln!("keymap: unknown action {other}"),
    }
}

/// Read the keymap file, writing the default one first if it is absent, so the file is editable
/// and the next launch picks the edit up.
fn load_keymap(cx: &mut App) {
    let path = keymap_path();
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(_) => {
            let _ = std::fs::create_dir_all(path.parent().unwrap_or(&path));
            let _ = std::fs::write(&path, DEFAULT_KEYMAP);
            DEFAULT_KEYMAP.to_owned()
        }
    };
    let parsed: std::collections::BTreeMap<String, String> = match serde_json::from_str(&text) {
        Ok(parsed) => parsed,
        Err(error) => {
            eprintln!("keymap {}: {error}", path.display());
            return;
        }
    };
    for (keystroke, action) in parsed {
        bind_action(cx, &keystroke, &action);
    }
}

/// A selected row carries the muted surface; an unselected one carries none, and the panel shows
/// through. GPUI 0.11 has no `when` combinator on an element, so the branch is a function.
fn row_bg(row: Div, selected: bool, colour: Hsla) -> Div {
    if selected { row.bg(colour) } else { row }
}

/// The two views of the document panel, as tabs in one dock group — the shape the egui
/// prototype's `SidePanel` fakes with hand-drawn tabs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DocView {
    Structure,
    Marks,
}

impl DocView {
    fn name(self) -> &'static str {
        match self {
            DocView::Structure => "Structure",
            DocView::Marks => "Marks",
        }
    }
}

pub struct DocPanel {
    view: DocView,
    spike: Entity<WaveformView>,
    /// The label of the selected mark. One field for the selection, not one per row: the panel is
    /// the editor and the caret has one place to be.
    label: Entity<InputState>,
    /// The mark the field last showed, so a new selection re-syncs it and a sync does not read as
    /// typing.
    shown: Option<Target>,
    focus: FocusHandle,
    _spike_subscription: Option<Subscription>,
    _label_subscription: Option<Subscription>,
}

impl DocPanel {
    pub(crate) fn new(
        view: DocView,
        spike: Entity<WaveformView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let label = cx.new(|cx| InputState::new(window, cx).placeholder("label"));
        let mut panel = Self {
            view,
            spike: spike.clone(),
            label: label.clone(),
            shown: None,
            focus: cx.focus_handle(),
            _spike_subscription: None,
            _label_subscription: None,
        };

        panel._label_subscription = Some(cx.subscribe(&label, |this, _, event, cx| {
            match event {
                InputEvent::Change => {
                    let text = this.label.read(cx).value().to_string();
                    this.spike.update(cx, |spike, cx| {
                        spike.set_label(text);
                        cx.notify();
                    });
                }
                // A new stretch of typing opens one undo step, not one per character.
                InputEvent::Focus => this.spike.update(cx, |spike, _| spike.begin_label_edit()),
                _ => {}
            }
        }));

        // The field follows the selection, and `prompt on place` puts the caret in it as soon as
        // a mark appears.
        panel._spike_subscription = Some(cx.observe_in(&spike, window, |this, spike, window, cx| {
            let selected = spike.read(cx).selected();
            let label = spike.read(cx).selected_label();
            if selected != this.shown
                || this.label.read(cx).value().as_ref() != label.as_str()
            {
                this.shown = selected;
                this.label.update(cx, |state, cx| {
                    state.set_value(label, window, cx);
                });
            }
            let prompt = spike.update(cx, |spike, _| spike.take_label_focus());
            if prompt {
                this.label
                    .update(cx, |state, cx| state.focus(window, cx));
            }
            cx.notify();
        }));
        panel
    }
}

impl BasePanel for DocPanel {
    fn panel_name(&self) -> &'static str {
        self.view.name()
    }
}

impl Panel for DocPanel {
    fn title(&mut self, _: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.view.name()
    }
}

impl EventEmitter<PanelEvent> for DocPanel {}

impl Focusable for DocPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for DocPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let structure = self.spike.read(cx).structure();
        let muted = cx.theme().colors.muted_foreground;
        let row = |title: String, detail: String| {
            div()
                .flex()
                .flex_row()
                .justify_between()
                .gap_2()
                .py_1()
                .border_b_1()
                .border_color(cx.theme().colors.border)
                .child(div().child(title))
                .child(div().text_color(muted).child(detail))
        };

        let body = div()
            .id("doc-body")
            .flex()
            .flex_col()
            .size_full()
            .overflow_y_scroll()
            .px_3()
            .py_2()
            .text_size(px(12.0));

        match self.view {
            DocView::Structure => body
                .child(
                    div()
                        .pb_2()
                        .text_color(muted)
                        .child(format!(
                            "{} parts · {} passes over {}",
                            structure.parts.len(),
                            structure.occurrences.len(),
                            layout::timecode(structure.duration())
                        )),
                )
                .children(structure.occurrences.iter().enumerate().map(|(index, pass)| {
                    let part = &structure.parts[pass.part];
                    row(
                        format!("{} {}", index + 1, part.name),
                        layout::timecode(pass.start),
                    )
                }))
                .into_any_element(),
            DocView::Marks => self.render_marks(body, cx).into_any_element(),
        }
    }
}

impl DocPanel {
    /// The marks panel as #11 asks for it: a switchboard over the six questions, a label field for
    /// the selected mark, and a layer list that places, shows, isolates and deletes without the
    /// canvas. The egui pass found that the panel has to be the editor, not only the readout.
    fn render_marks(&mut self, body: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        let document = self.spike.read(cx).document();
        let selected = self.spike.read(cx).selected();
        let armed = self.spike.read(cx).armed_layer();
        let only = self.spike.read(cx).only();
        let muted = cx.theme().colors.muted_foreground;
        let border = cx.theme().colors.border;
        let selected_bg = cx.theme().colors.muted;

        let switchboard = div().flex().flex_row().flex_wrap().gap_1().pb_2().children(
            SwitchRow::ALL.iter().map(|row| {
                let row = *row;
                Button::new(format!("switch-{}", row.title()))
                    .small()
                    .label(format!("{}: {}", row.title(), self.spike.read(cx).switch_value(row)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.spike.update(cx, |spike, cx| {
                            spike.cycle_switch(row);
                            cx.notify();
                        });
                    }))
            }),
        );

        let label_row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .pb_2()
            .child(div().text_color(muted).child("label"))
            .child(
                // A field that asks for the rest of its row widens a resizable panel, and a wider
                // row hands it more room: the egui pass's finding. Fixed width, not `flex_1`.
                div()
                    .w(px(150.0))
                    .flex_none()
                    .child(Input::new(&self.label).small().cleanable(false)),
            )
            .child(match selected {
                Some(target) => Button::new(("delete-selected", target.mark))
                    .small()
                    .label("Delete")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.spike.update(cx, |spike, cx| {
                            spike.delete_target(target, cx);
                            cx.notify();
                        });
                    })),
                None => Button::new("delete-selected-none").small().label("Delete").disabled(true),
            });

        let layers = document.layers.iter().enumerate().map(|(index, layer)| {
            let is_armed = armed == Some(index);
            let hidden = !layer.visible || only.is_some_and(|only| only != index);
            // Two rows, not one: four controls in a 320 px panel clipped the switch labels on
            // the first render of this shot.
            let head = div()
                .flex()
                .flex_col()
                .gap_1()
                .py_1()
                .border_b_1()
                .border_color(border)
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(
                            Button::new(("arm-layer", index))
                                .small()
                                .label(format!(
                                    "{} {}{}",
                                    index + 1,
                                    layer.name,
                                    if is_armed { " · editing" } else { "" }
                                ))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.spike.update(cx, |spike, cx| {
                                        spike.arm(index);
                                        cx.notify();
                                    });
                                })),
                        )
                        .child(div().flex_1())
                        .child(
                            Button::new(("place-here", index))
                                .small()
                                .label("+")
                                .tooltip("Place a mark at the playhead")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.spike.update(cx, |spike, cx| {
                                        spike.place_at_playhead(index);
                                        cx.notify();
                                    });
                                })),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .child(
                            Switch::new(("only", index))
                                .small()
                                .checked(only == Some(index))
                                .label("only")
                                .on_change(cx.listener(move |this, checked, _, cx| {
                                    let checked: bool = *checked;
                                    this.spike.update(cx, |spike, cx| {
                                        spike.set_only(checked.then_some(index));
                                        cx.notify();
                                    });
                                })),
                        )
                        .child(
                            Switch::new(("shown", index))
                                .small()
                                .checked(layer.visible)
                                .label("shown")
                                .on_change(cx.listener(move |this, checked, _, cx| {
                                    let checked: bool = *checked;
                                    this.spike.update(cx, |spike, cx| {
                                        spike.set_layer_visible(index, checked);
                                        cx.notify();
                                    });
                                })),
                        ),
                );

            let marks = layer.marks.iter().map(|mark| {
                let target = Target {
                    layer: index,
                    mark: mark.id,
                };
                let is_selected = selected == Some(target);
                row_bg(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .px_1(),
                    is_selected,
                    selected_bg,
                )
                    .child(
                        Button::new(("seek", mark.id))
                            .small()
                            .label(layout::timecode(mark.time))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.spike.update(cx, |spike, cx| {
                                    spike.seek_to(target);
                                    cx.notify();
                                });
                            })),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .text_color(if mark.label.is_empty() { muted } else { cx.theme().colors.foreground })
                            .child(if mark.label.is_empty() {
                                "untitled".to_owned()
                            } else {
                                mark.label.clone()
                            }),
                    )
                    .child(
                        Button::new(("delete-mark", mark.id))
                            .small()
                            .label("×")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.spike.update(cx, |spike, cx| {
                                    spike.delete_target(target, cx);
                                    cx.notify();
                                });
                            })),
                    )
                    .into_any_element()
            });

            div()
                .flex()
                .flex_col()
                .pb_2()
                .opacity(if hidden { 0.55 } else { 1.0 })
                .child(head)
                .children(marks)
                .into_any_element()
        });

        body.child(
            div().pb_2().text_color(muted).child(format!(
                "{} layers · {} marks · {} undo steps",
                document.layers.len(),
                document.count(),
                self.spike.read(cx).undo_depth()
            )),
        )
        .child(switchboard)
        .child(label_row)
        .children(layers)
    }
}

/// The canvas, wrapped so the dock can hold it as the centre panel.
pub struct WavePanel {
    spike: Entity<WaveformView>,
    focus: FocusHandle,
}

impl WavePanel {
    pub(crate) fn new(spike: Entity<WaveformView>, cx: &mut App) -> Self {
        Self {
            spike,
            focus: cx.focus_handle(),
        }
    }
}

impl BasePanel for WavePanel {
    fn panel_name(&self) -> &'static str {
        "Waveform"
    }

    fn closable(&self, _: &App) -> bool {
        false
    }
}

impl Panel for WavePanel {
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        "Waveform"
    }
}

impl EventEmitter<PanelEvent> for WavePanel {}

impl Focusable for WavePanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for WavePanel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.spike.clone())
    }
}

/// The window: a header, the dock, a footer, and the palette over everything.
pub struct Workspace {
    spike: Entity<WaveformView>,
    dock: Entity<DockArea>,
    palette: Entity<CommandState>,
    palette_open: bool,
    layout_path: PathBuf,
    focus: FocusHandle,
    _dock_subscription: Option<Subscription>,
}

/// Make the three panels rebuildable from a persisted layout. `DockArea::load` resolves a panel
/// name through this registry; a name it does not know becomes a placeholder, which is how a
/// layout written by a build that had more panels survives a round trip.
pub(crate) fn register_panels(spike: &Entity<WaveformView>, cx: &mut App) {
    let weak = spike.downgrade();
    register_panel(cx, "Structure", move |_, window, cx| {
        let spike = weak.upgrade().expect("the waveform view outlives its panels");
        panel_handle(cx.new(|cx| DocPanel::new(DocView::Structure, spike, window, cx)))
    });
    let weak = spike.downgrade();
    register_panel(cx, "Marks", move |_, window, cx| {
        let spike = weak.upgrade().expect("the waveform view outlives its panels");
        panel_handle(cx.new(|cx| DocPanel::new(DocView::Marks, spike, window, cx)))
    });
    let wave = spike.clone();
    register_panel(cx, "Waveform", move |_, _, cx| {
        panel_handle(cx.new(|cx| WavePanel::new(wave.clone(), cx)))
    });
}

/// The arrangement a first launch opens on: the wave in the centre, the document tabbed on the
/// right.
pub(crate) fn default_arrangement(
    dock: &mut DockArea,
    spike: &Entity<WaveformView>,
    window: &mut Window,
    cx: &mut Context<DockArea>,
) {
    let wave = cx.new(|cx| WavePanel::new(spike.clone(), cx));
    dock.add_panel(wave, DockPlacement::Center, None, window, cx);
    let structure = cx.new(|cx| DocPanel::new(DocView::Structure, spike.clone(), window, cx));
    dock.add_panel(structure, DockPlacement::Right, Some(px(300.0)), window, cx);
    let marks = cx.new(|cx| DocPanel::new(DocView::Marks, spike.clone(), window, cx));
    dock.add_panel(marks, DockPlacement::Right, Some(px(300.0)), window, cx);
}

impl Workspace {
    pub fn new(spike: Entity<WaveformView>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        load_keymap(cx);
        register_panels(&spike, cx);

        let (dock, _skin) = DockSkin::dock_area("spike", Some(1), window, cx);
        let layout_path = layout_path();
        let mut workspace = Self {
            spike: spike.clone(),
            dock: dock.clone(),
            palette: cx.new(|cx| CommandState::new(window, cx)),
            palette_open: false,
            layout_path,
            focus: cx.focus_handle(),
            _dock_subscription: None,
        };

        let spike_for_dock = spike.clone();
        dock.update(cx, |dock, cx| {
            default_arrangement(dock, &spike_for_dock, window, cx)
        });
        workspace.restore_layout(window, cx);
        // Write the layout once on startup, so the file exists before anything is dragged and the
        // next launch has something to restore.
        workspace.save_layout(window, cx);

        workspace._dock_subscription = Some(cx.subscribe_in(
            &workspace.dock,
            window,
            |this, _dock, event, window, cx| {
                if matches!(event, DockEvent::LayoutChanged) {
                    this.save_layout(window, cx);
                }
            },
        ));
        workspace
    }

    /// Read the layout written by the last session. A panel this build does not know is carried
    /// forward by the dock as a placeholder, which is why the registry above exists.
    fn restore_layout(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Ok(text) = std::fs::read_to_string(&self.layout_path) else {
            return;
        };
        match serde_json::from_str::<DockAreaState>(&text) {
            Ok(state) => {
                let dock = self.dock.clone();
                dock.update(cx, |dock, cx| {
                    if let Err(error) = dock.load(state, window, cx) {
                        eprintln!("dock layout: {error}");
                    }
                });
                println!("dock layout: restored from {}", self.layout_path.display());
            }
            Err(error) => eprintln!("dock layout {}: {error}", self.layout_path.display()),
        }
    }

    fn save_layout(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let state = self.dock.read(cx).dump(cx);
        let _ = std::fs::create_dir_all(self.layout_path.parent().unwrap_or(&self.layout_path));
        match serde_json::to_string_pretty(&state) {
            Ok(text) => {
                if let Err(error) = std::fs::write(&self.layout_path, text) {
                    eprintln!("dock layout: {error}");
                }
            }
            Err(error) => eprintln!("dock layout: {error}"),
        }
    }

    fn act_toggle_palette(&mut self, _: &TogglePalette, _: &mut Window, cx: &mut Context<Self>) {
        self.palette_open = !self.palette_open;
        cx.notify();
    }

    fn act_panel_right(&mut self, _: &PanelRight, window: &mut Window, cx: &mut Context<Self>) {
        let dock = self.dock.clone();
        dock.update(cx, |dock, cx| {
            dock.toggle_dock(DockPlacement::Right, window, cx);
        });
        cx.notify();
    }

    fn act_panel_off(&mut self, _: &PanelOff, window: &mut Window, cx: &mut Context<Self>) {
        let dock = self.dock.clone();
        dock.update(cx, |dock, cx| {
            if dock.is_dock_open(DockPlacement::Right) {
                dock.toggle_dock(DockPlacement::Right, window, cx);
            }
        });
        cx.notify();
    }

    /// The command list. Every item carries the same `Action` the keymap binds, so the palette
    /// and the keyboard cannot drift apart — which is the property #5 asked for.
    fn commands(&self, _cx: &mut Context<Self>) -> Vec<CommandItem> {
        use crate::view::{
            CycleLayer, DeleteMark, Fit, Isolate, NextTheme, PanelOff, PanelRight, Redo,
            SeekBack, SeekForward, TogglePlayhead, Undo, ZoomIn, ZoomOut, ZoomSelection,
        };
        let item = |label: &str, action: Box<dyn Action>| CommandItem::new().label(label).action(action);
        vec![
            item("Fit piece", Box::new(Fit)),
            item("Zoom the selection to one line", Box::new(ZoomSelection)),
            item("Isolate the selection", Box::new(Isolate)),
            item("Run the playhead", Box::new(TogglePlayhead)),
            item("Theme: next", Box::new(NextTheme)),
            item("Zoom in", Box::new(ZoomIn)),
            item("Zoom out", Box::new(ZoomOut)),
            item("Seek back one second", Box::new(SeekBack)),
            item("Seek forward one second", Box::new(SeekForward)),
            item("Panel: toggle the document", Box::new(PanelRight)),
            item("Panel: off", Box::new(PanelOff)),
            item("Delete the selected mark", Box::new(DeleteMark)),
            item("Undo", Box::new(Undo)),
            item("Redo", Box::new(Redo)),
            item("Cycle the layer being edited", Box::new(CycleLayer)),
        ]
    }

    fn palette_overlay(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.palette_open {
            return None;
        }
        let commands = self.commands(cx);
        let weak = cx.weak_entity();
        let close = move |_: &mut Window, cx: &mut App| {
            if let Some(this) = weak.upgrade() {
                this.update(cx, |this, cx| {
                    this.palette_open = false;
                    cx.notify();
                });
            }
        };
        let close_confirm = close.clone();
        Some(
            div()
                .absolute()
                .top(px(48.0))
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .child(
                    div()
                        .w(px(520.0))
                        .max_h(px(420.0))
                        .bg(cx.theme().colors.background)
                        .border_1()
                        .border_color(cx.theme().colors.border)
                        .rounded_lg()
                        .shadow_lg()
                        .p_2()
                        .child(
                            Command::new(&self.palette)
                                .items(commands)
                                .placeholder("Type a command")
                                .bordered(false)
                                .on_confirm(move |_index, window, cx| close_confirm(window, cx))
                                .on_cancel(close),
                        ),
                )
                .into_any_element(),
        )
    }

    fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let muted = theme.colors.muted_foreground;
        let spike = self.spike.clone();
        let breaker = self.spike.read(cx).breaker();
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap_3()
            .px_3()
            .py_2()
            .flex_none()
            .bg(theme.colors.background)
            .border_b_1()
            .border_color(theme.colors.border)
            .text_color(theme.colors.foreground)
            .text_size(px(12.0))
            .child(
                Button::new("breaker")
                    .small()
                    .label(format!("Line break: {}", breaker.label()))
                    .on_click(cx.listener(|this, _, _window, cx| {
                        this.spike.update(cx, |spike, cx| {
                            spike.cycle_breaker();
                            cx.notify();
                        });
                        cx.notify();
                    })),
            )
            .child(
                Button::new("fit")
                    .small()
                    .label("Fit piece")
                    .on_click(cx.listener(|this, _, _window, cx| {
                        this.spike.update(cx, |spike, cx| {
                            spike.fit();
                            cx.notify();
                        });
                        cx.notify();
                    })),
            )
            .child(
                Button::new("palette")
                    .small()
                    .label("Commands")
                    .on_click(cx.listener(|this, _, _window, cx| {
                        this.palette_open = !this.palette_open;
                        cx.notify();
                    })),
            )
            .child(
                Switch::new("play")
                    .small()
                    .checked(self.spike.read(cx).playing())
                    .label("Playhead")
                    .on_change(cx.listener(|this, checked, _window, cx| {
                        let checked: bool = *checked;
                        this.spike.update(cx, |spike, cx| {
                            spike.set_playing(checked, cx);
                            cx.notify();
                        });
                    })),
            )
            .child(div().text_color(muted).child({
                let spike = spike.read(cx);
                format!(
                    "zoom {:.0} px/s · {} lines · {} marks",
                    spike.zoom(),
                    spike.line_count(),
                    spike.mark_count()
                )
            }))
            .child(div().text_color(muted).child({
                let spike = spike.read(cx);
                format!(
                    "{} · scroll {} · {} · playhead {}",
                    spike.part_palette_label(),
                    spike.scroll_model_label(),
                    spike.theme_label(),
                    spike.playhead_timecode()
                )
            }))
    }
}

impl Render for Workspace {
    // See `WaveformView::render`: `AnyElement` unifies the early returns, at the cost of a boxed
    // frame root and a refined signature.
    #[allow(refining_impl_trait)]
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let footer = {
            let spike = self.spike.read(cx);
            format!(
                "{} · {} lines at {:.0} px · {} marks",
                spike.duration_timecode(),
                spike.line_count(),
                spike.line_height(),
                spike.mark_count()
            )
        };
        let palette = self.palette_overlay(_window, cx);
        div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(cx.theme().colors.background)
            .text_color(cx.theme().colors.foreground)
            .track_focus(&self.focus)
            .key_context("workspace")
            .on_action(cx.listener(Self::act_toggle_palette))
            .on_action(cx.listener(Self::act_panel_right))
            .on_action(cx.listener(Self::act_panel_off))
            .child(self.header(cx))
            .child(div().flex_1().overflow_hidden().child(self.dock.clone()))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_3()
                    .px_3()
                    .py_1()
                    .flex_none()
                    .text_size(px(10.5))
                    .text_color(cx.theme().colors.muted_foreground)
                    .child(footer)
                    .child(format!("dock layout: {}", self.layout_path.display())),
            )
            .children(palette)
            .into_any_element()
    }
}

