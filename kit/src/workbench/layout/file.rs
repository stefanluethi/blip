//! The saved form of a layout, part of a preset: the tree of groups with the views
//! and their settings as leaves.

use crate::widgets::view::{View, ViewId};
use egui_tiles::{Container, ContainerKind, Tile, TileId, Tiles, Tree};
use std::collections::HashMap;

/// A place in the saved form of a layout, see [`super::Layout::to_saved`]: a group, or a
/// view with its settings.
#[derive(serde::Deserialize, serde::Serialize, Clone)]
// a layout has a few dozen nodes at most, and most of them are views
#[allow(clippy::large_enum_variant)]
pub enum Node {
    Group(Group),
    View(View),
}

/// A saved group, with its children in their order.
#[derive(serde::Deserialize, serde::Serialize, Clone)]
pub struct Group {
    pub name: String,
    pub kind: GroupKind,
    pub children: Vec<Node>,
    /// Relative sizes of the children of a vertical or horizontal group.
    #[serde(default)]
    pub shares: Vec<f32>,
    /// Index of the shown child of a tab group.
    #[serde(default)]
    pub active: Option<usize>,
}

named_enum! {
    #[derive(serde::Deserialize, serde::Serialize, Clone, Copy, PartialEq, Eq, Debug)]
    pub enum GroupKind {
        Tabs => "Tabs",
        Vertical => "Vertical",
        Horizontal => "Horizontal",
    }
}

impl GroupKind {
    pub fn icon(self) -> &'static str {
        match self {
            GroupKind::Tabs => egui_phosphor::regular::TABS,
            GroupKind::Vertical => egui_phosphor::regular::ROWS,
            GroupKind::Horizontal => egui_phosphor::regular::COLUMNS,
        }
    }

    pub fn of(container: &Container) -> Self {
        match container.kind() {
            ContainerKind::Tabs => GroupKind::Tabs,
            ContainerKind::Horizontal => GroupKind::Horizontal,
            // grids are not created by blip
            ContainerKind::Vertical | ContainerKind::Grid => GroupKind::Vertical,
        }
    }

    pub fn container_kind(self) -> ContainerKind {
        match self {
            GroupKind::Tabs => ContainerKind::Tabs,
            GroupKind::Vertical => ContainerKind::Vertical,
            GroupKind::Horizontal => ContainerKind::Horizontal,
        }
    }
}

/// Saves the tiles of `tree`, with the group names from `group_names`: nothing for the
/// empty layout. A view refers to another by the number of that view in the saved order.
pub(super) fn save(tree: &Tree<View>, group_names: &HashMap<TileId, String>) -> Option<Node> {
    let mut views = vec![];
    let mut node = save_node(&tree.tiles, tree.root?, group_names, &mut views)?;
    let numbers: HashMap<ViewId, ViewId> = (views.iter().enumerate())
        .map(|(number, tile_id)| (ViewId(tile_id.0), ViewId(number as u64)))
        .collect();
    node.relink(&|id| numbers.get(&id).copied());
    Some(node)
}

/// Restores the tiles of a saved layout, returns the tree and the group names.
pub(super) fn load(saved: Option<Node>) -> (Tree<View>, HashMap<TileId, String>) {
    let mut group_names = HashMap::new();
    let Some(saved) = saved else {
        return (Tree::empty(egui::Id::unique("layout")), group_names);
    };
    let mut tiles = Tiles::default();
    let mut views = vec![];
    let root = load_node(&mut tiles, &mut group_names, saved, &mut views);
    // the numbers of the views in the saved order become their tiles
    for &tile_id in &views {
        if let Some(Tile::Pane(view)) = tiles.get_mut(tile_id) {
            view.relink(|ViewId(number)| {
                let tile_id = views.get(usize::try_from(number).ok()?)?;
                Some(ViewId(tile_id.0))
            });
        }
    }
    (
        Tree::new(egui::Id::unique("layout"), root, tiles),
        group_names,
    )
}

impl Node {
    /// Changes the views the views of the node refer to by `map`, see [`View::relink`].
    fn relink(&mut self, map: &impl Fn(ViewId) -> Option<ViewId>) {
        match self {
            Node::View(view) => view.relink(map),
            Node::Group(group) => group
                .children
                .iter_mut()
                .for_each(|child| child.relink(map)),
        }
    }
}

/// The saved form of `tile_id`, the views in it added to `views` in their order.
fn save_node(
    tiles: &Tiles<View>,
    tile_id: TileId,
    group_names: &HashMap<TileId, String>,
    views: &mut Vec<TileId>,
) -> Option<Node> {
    match tiles.get(tile_id)? {
        Tile::Pane(view) => {
            views.push(tile_id);
            Some(Node::View(view.clone()))
        }
        Tile::Container(container) => {
            let child_ids = container.children_vec();
            let (shares, active) = match container {
                Container::Linear(linear) => (
                    child_ids.iter().map(|&id| linear.shares[id]).collect(),
                    None,
                ),
                Container::Tabs(tabs) => (
                    vec![],
                    child_ids.iter().position(|&id| Some(id) == tabs.active),
                ),
                Container::Grid(_) => (vec![], None),
            };
            Some(Node::Group(Group {
                name: group_names.get(&tile_id).cloned().unwrap_or_default(),
                kind: GroupKind::of(container),
                children: child_ids
                    .iter()
                    .filter_map(|&id| save_node(tiles, id, group_names, views))
                    .collect(),
                shares,
                active,
            }))
        }
    }
}

/// Inserts the tiles of `node` into `tiles`, the views in it added to `views` in their
/// order.
fn load_node(
    tiles: &mut Tiles<View>,
    group_names: &mut HashMap<TileId, String>,
    node: Node,
    views: &mut Vec<TileId>,
) -> TileId {
    let group = match node {
        Node::View(view) => {
            let tile_id = tiles.insert_pane(view);
            views.push(tile_id);
            return tile_id;
        }
        Node::Group(group) => group,
    };
    let children: Vec<TileId> = group
        .children
        .into_iter()
        .map(|node| {
            let tile_id = load_node(tiles, group_names, node, views);
            match tiles.get_pane(&tile_id) {
                // a tab is a group: a view saved as a tab, before that was so, gets a tab
                // of its own named after it
                Some(view) if group.kind == GroupKind::Tabs => {
                    let name = view.name.clone();
                    let tab = tiles.insert_vertical_tile(vec![tile_id]);
                    group_names.insert(tab, name);
                    tab
                }
                _ => tile_id,
            }
        })
        .collect();

    let mut container = Container::new(group.kind.container_kind(), children.clone());
    match &mut container {
        Container::Linear(linear) if group.shares.len() == children.len() => {
            for (&id, &share) in children.iter().zip(&group.shares) {
                linear.shares.set_share(id, share);
            }
        }
        Container::Tabs(tabs) => {
            if let Some(&active) = group.active.and_then(|index| children.get(index)) {
                tabs.set_active(active);
            }
        }
        _ => {}
    }
    let tile_id = tiles.insert_container(container);
    group_names.insert(tile_id, group.name);
    tile_id
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::view::{ViewKind, ViewType, distribution};

    #[test]
    fn layout_survives_save_and_load() {
        // verifies REQ_LAY_BARE_SAVED, REQ_LIB_LAYOUT_SAVED
        let file = Node::Group(Group {
            name: "Main".to_owned(),
            kind: GroupKind::Vertical,
            children: vec![
                Node::View(View::new(ViewType::Plot, "Plot 1".to_owned())),
                Node::Group(Group {
                    name: "Side by side".to_owned(),
                    kind: GroupKind::Horizontal,
                    children: vec![
                        Node::View(View::new(ViewType::Plot, "Plot 2".to_owned())),
                        Node::View(View::new(ViewType::Logs, "Logs".to_owned())),
                    ],
                    shares: vec![2.0, 1.0],
                    active: None,
                }),
            ],
            shares: vec![1.0, 1.0],
            active: None,
        });
        let bytes = serde_cbor_2::to_vec(&file).unwrap();

        let (tree, group_names) = load(Some(serde_cbor_2::from_slice(&bytes).unwrap()));
        let saved = save(&tree, &group_names);
        assert_eq!(serde_cbor_2::to_vec(&saved).unwrap(), bytes);
    }

    #[test]
    fn layouts_survive_json() {
        // verifies REQ_FILE_PRESETS, REQ_VIS_DIST_SHOW, REQ_VIS_DIST_WHISKERS, REQ_VIS_HIST_SAVED
        let mut views: Vec<Node> = ViewType::BUILT_IN
            .into_iter()
            .enumerate()
            .map(|(index, view_type)| {
                let mut view = View::new(view_type, format!("View {index}"));
                if let Some(selection) = view.selection_mut() {
                    selection.paths.insert("imu.acc[1]".to_owned());
                }
                Node::View(view)
            })
            .collect();
        if let Node::View(view) = &mut views[0] {
            view.formats
                .set("imu.acc[1]", crate::store::numbers::DisplayFormat::Hex);
        }
        // a distribution with all its settings changed, following the plot, view 0
        for node in &mut views {
            if let Node::View(View {
                kind: ViewKind::Distribution(distribution),
                ..
            }) = node
            {
                distribution.show = distribution::Show::Both;
                distribution.whiskers = distribution::Whiskers::P5;
                distribution.bins = distribution::BinMode::Width;
                distribution.bin_count = 12;
                distribution.bin_width = 0.5;
                distribution.range = crate::widgets::view::Ends::fixed((-1.0, 2.0));
                distribution.counts = distribution::CountScale::Log;
                distribution.orientation = distribution::Orientation::Sideways;
                distribution.axis_side = distribution::AxisSide::Right;
                distribution.link = Some(ViewId(0));
                distribution.markers = distribution::Markers::MeanSigma;
            }
        }
        let file = Node::Group(Group {
            name: "Views".to_owned(),
            kind: GroupKind::Tabs,
            shares: vec![1.5; views.len()],
            children: views,
            active: None,
        });
        let cbor = serde_cbor_2::to_vec(&file).unwrap();

        let json = serde_json::to_vec_pretty(&file).unwrap();
        let text = String::from_utf8_lossy(&json);
        for setting in [
            r#""bins": "Width""#,
            r#""axis_side": "Right""#,
            r#""link": 0"#,
        ] {
            assert!(text.contains(setting), "{setting}");
        }
        let file: Node = serde_json::from_slice(&json).unwrap();
        assert_eq!(serde_cbor_2::to_vec(&file).unwrap(), cbor);
    }
}
