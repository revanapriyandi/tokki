//! Jembatan ke pembaca layar lewat UI Automation, memakai AccessKit.

use accesskit::{
    Action, ActionData, ActionHandler, ActionRequest, ActivationHandler, Live, Node, NodeId, Rect, Role,
    TreeId, TreeInfo, TreeUpdate,
};
use accesskit_windows::{Adapter, HWND, LPARAM, QueuedEvents, WPARAM};

use super::super::ui::{Request, Ui};

const ROOT: NodeId = NodeId(1);

/// Yang dikerjakan saat pembaca layar meminta sesuatu. Dipanggil dari thread lain.
type Send = Box<dyn Fn(Request) + std::marker::Send>;

pub struct Bridge(Adapter);

struct Actions(Send);

impl ActionHandler for Actions {
    fn do_action(&mut self, request: ActionRequest) {
        let id = request.target_node.0;
        let wanted = match (request.action, request.data) {
            // Tombol yang membuka sesuatu dilaporkan ke Windows sebagai buka dan tutup, bukan klik.
            (Action::Click | Action::Expand | Action::Collapse, _) => Request::Click(id),
            (Action::Focus, _) => Request::Focus(id),
            (Action::SetValue, Some(ActionData::Value(text))) => Request::SetValue(id, text.into()),
            _ => return,
        };
        self.0(wanted);
    }
}

struct Now<'a>(&'a Ui);

impl ActivationHandler for Now<'_> {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        Some(tree(self.0))
    }
}

impl Bridge {
    pub fn new(window: windows::Win32::Foundation::HWND, send: Send) -> Self {
        Self(Adapter::new(HWND(window.0), false, Actions(send)))
    }

    /// Hanya menyusun pohonnya bila memang ada yang membacanya.
    pub fn update(&mut self, ui: &Ui) -> Option<QueuedEvents> {
        self.0.update_if_active(|| tree(ui))
    }

    pub fn focused(&mut self, focused: bool) -> Option<QueuedEvents> {
        self.0.update_window_focus_state(focused)
    }

    pub fn answer(&mut self, ui: &Ui, wparam: usize, lparam: isize) -> Option<isize> {
        let answer = self.0.handle_wm_getobject(WPARAM(wparam), LPARAM(lparam), &mut Now(ui))?;
        let result: accesskit_windows::LRESULT = answer.into();
        Some(result.0)
    }
}

/// Semua bagian yang terlihat, urut seperti di layar. Isi di balik dialog tidak ikut dibaca.
fn tree(ui: &Ui) -> TreeUpdate {
    let scale = f64::from(ui.canvas.scale());
    let top = ui.nodes.iter().map(|node| node.layer).max().unwrap_or(0);
    let mut root = Node::new(Role::Window);
    root.set_label("Tokki");
    root.set_language(if ui.words.english { "en" } else { "id" });
    let mut nodes = Vec::with_capacity(ui.nodes.len() + 1);
    let mut known = std::collections::HashSet::from([ROOT.0]);
    for one in ui.nodes.iter().filter(|node| node.layer == top) {
        if !known.insert(one.id) {
            continue;
        }
        let mut node = Node::new(one.role);
        // Teks biasa dibaca dari nilainya, sedangkan yang lain dari namanya.
        if one.role == Role::Label {
            node.set_value(one.label.as_str());
        } else {
            node.set_label(one.label.as_str());
        }
        if !one.value.is_empty() || one.editable {
            node.set_value(one.value.as_str());
        }
        if !one.hint.is_empty() {
            node.set_description(one.hint.as_str());
        }
        let area = one.area;
        node.set_bounds(Rect {
            x0: f64::from(ui.origin.0 + area.x) * scale,
            y0: f64::from(ui.origin.1 + area.y) * scale,
            x1: f64::from(ui.origin.0 + area.right()) * scale,
            y1: f64::from(ui.origin.1 + area.bottom()) * scale,
        });
        if one.disabled {
            node.set_disabled();
        } else if one.clickable {
            node.add_action(Action::Click);
            node.add_action(Action::Focus);
        }
        if one.editable {
            node.add_action(Action::SetValue);
        }
        if let Some(toggled) = one.toggled {
            if matches!(one.role, Role::RadioButton | Role::ListBoxOption) {
                node.set_selected(toggled == accesskit::Toggled::True);
            }
            node.set_toggled(toggled);
        }
        if let Some(open) = one.expanded {
            node.set_expanded(open);
            if one.clickable && !one.disabled {
                node.add_action(if open { Action::Collapse } else { Action::Expand });
            }
        }
        if let Some([value, least, most]) = one.range {
            node.set_numeric_value(value);
            node.set_min_numeric_value(least);
            node.set_max_numeric_value(most);
        }
        if one.live {
            node.set_live(Live::Polite);
        }
        root.push_child(NodeId(one.id));
        nodes.push((NodeId(one.id), node));
    }
    let focus = ui.focus.filter(|focus| *focus != ROOT.0 && known.contains(focus)).map_or(ROOT, NodeId);
    nodes.push((ROOT, root));
    TreeUpdate { nodes, tree: Some(TreeInfo::new(ROOT)), tree_id: TreeId::ROOT, focus }
}
