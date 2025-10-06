use rand::Rng;
use serde::Serialize;
use tauri::Position;

// #[derive(Serialize, Clone)]
// pub struct Grid {
//     nodes: Vec<Node>,
//     pub(crate) edges: Vec<Vec<Option<Edge>>>,
//     streets: Vec<Street>,
// }
//
// impl Grid {
//     pub fn new() -> Self {
//         Self{ nodes: vec![], edges: vec![], streets: vec![] }
//     }
//
//     pub fn add_street(&mut self, street: Street) {
//         self.streets.push(street);
//     }
//
//     pub fn setup_nodes(&mut self) {
//         for street in &self.streets {
//             for node in street.nodes.iter() {
//                 self.nodes.push(node.clone());
//             }
//         }
//     }
//
//     pub fn setup_edges_vector(&mut self) {
//         self.setup_nodes();
//
//         let mut counter = 0;
//         self.edges = vec![vec![None::<Edge>; self.nodes.len()]; self.nodes.len()];
//
//         for street in &self.streets {
//             // println!("{:?}", street);
//
//             for (i, node) in street.nodes.iter().enumerate() {
//                 // println!("i: {} - c: {}", i, counter);
//
//                 self.nodes.push(node.clone());
//
//                 if i > 0 {
//                     // println!("added new edge {:?}", self.edges);
//                     self.edges[counter - 1][counter] = Some(Edge::new());
//                 }
//                 counter += 1;
//             }
//         }
//     }
// }
//
// pub struct Agent {
//     node_a: Node,
//     node_b: Node,
//     t: f32,
// }
//
// #[derive(Debug)]
// pub struct Street {
//     nodes: Vec<Node>,
//     edges: Vec<Edge>,
// }
// impl Street {
//     pub fn new() -> Self {
//         Self { nodes: Vec::new(), edges: Vec::new() }
//     }
//     pub fn add_node(&mut self, node: Node) {
//         self.nodes.push(node);
//     }
//     pub fn add_nodes(&mut self, nodes: Vec<Node>) {
//         self.nodes = nodes;
//     }
// }
//
// #[derive(Debug, Clone)]
// pub struct Node {
//     id: u32,
//     map_location: Point,
// }
// impl Node {
//     pub fn new(id: u32, map_location: Point) -> Self {
//         Self { id, map_location }
//     }
// }
//
// #[derive(Debug, Clone)]
// pub struct Point {
//     x: i32,
//     y: i32,
// }
// impl Point {
//     pub fn new(x: i32, y: i32) -> Self {
//         Self { x, y }
//     }
// }

#[derive(Debug, Clone, Deserialize)]
pub struct Edge {
    #[serde(rename = "id")]
    osm_id: u64,
    
    #[serde(skip)]
    node_id: u64,

    name: String,

    highway: HighwayType,

    #[serde(skip)]
    speed_limit_actual: u32,

    #[serde(rename = "maxspeed")]
    speed_limit_base: u32,

    surface: Surface,

    #[serde(skip)]
    len: f32,
}
impl Edge {
    pub fn new(
        osm_id: u64,
        node_id: u64,
        name: String,
        highway: HighwayType,
        speed_limit_actual: u32,
        speed_limit_base: u32,
        surface: Surface,
        len: f32,
    ) -> Self {
        Self {
            osm_id,
            node_id,
            name,
            highway,
            speed_limit_actual,
            speed_limit_base,
            surface,
            len,
        }
    }
    pub fn set_len(&mut self, len: f32) {
        self.len = len;
    }
}

#[derive(Debug)]
pub struct Node {
    id: u64,
}
impl Node {
    pub fn new(id: u64) -> Self {
        Self { id }
    }
}

use strum_macros::EnumString;
use std::str::FromStr;
use serde::Deserialize;
#[derive(Debug, Clone, Deserialize, EnumString)]
#[serde(rename_all = "lowercase")]
pub enum HighwayType {
    Residential,
    Secondary,
    Service,
}

#[derive(Debug, Clone, Deserialize, EnumString)]
#[serde(rename_all = "snake_case")]
pub enum Surface {
    Asphalt,
    PavingStones,
}
