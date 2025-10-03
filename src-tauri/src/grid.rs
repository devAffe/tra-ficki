use rand::Rng;
use serde::Serialize;
use tauri::Position;

// #[derive(Serialize, Clone)]
pub struct Grid {
    nodes: Vec<Node>,
    pub(crate) edges: Vec<Vec<Option<Edge>>>,
    streets: Vec<Street>,
}

impl Grid {
    pub fn new() -> Self {
        Self{ nodes: vec![], edges: vec![], streets: vec![] }
    }

    pub fn add_street(&mut self, street: Street) {
        self.streets.push(street);
    }

    pub fn setup_nodes(&mut self) {
        for street in &self.streets {
            for node in street.nodes.iter() {
                self.nodes.push(node.clone());
            }
        }
    }

    pub fn setup_edges_vector(&mut self) {
        self.setup_nodes();
        
        let mut counter = 0;
        self.edges = vec![vec![None::<Edge>; self.nodes.len()]; self.nodes.len()];

        for street in &self.streets {
            // println!("{:?}", street);

            for (i, node) in street.nodes.iter().enumerate() {
                // println!("i: {} - c: {}", i, counter);

                self.nodes.push(node.clone());

                if i > 0 {
                    // println!("added new edge {:?}", self.edges);
                    self.edges[counter - 1][counter] = Some(Edge::new());
                }
                counter += 1;
            }
        }
    }
}

pub struct Agent {
    node_a: Node,
    node_b: Node,
    t: f32,
}

#[derive(Debug)]
pub struct Street {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
}
impl Street {
    pub fn new() -> Self {
        Self { nodes: Vec::new(), edges: Vec::new() }
    }
    pub fn add_node(&mut self, node: Node) {
        self.nodes.push(node);
    }
    pub fn add_nodes(&mut self, nodes: Vec<Node>) {
        self.nodes = nodes;
    }
}

#[derive(Debug, Clone)]
pub struct Node {
    id: u32,
    map_location: Point,
}
impl Node {
    pub fn new(id: u32, map_location: Point) -> Self {
        Self { id, map_location }
    }
}

#[derive(Debug, Clone)]
pub struct Point {
    x: i32,
    y: i32,
}
impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone)]
pub struct Edge {
    speed_limit: Option<u32>,
    stvo: Option<STVO>,
}
impl Edge {
    pub fn new() -> Self {
        Self { speed_limit: None, stvo: None }
    }
}

#[derive(Debug, Clone)]
pub enum STVO {
    Innerorts,
    Hoechstgeschwindigkeit50,
    SpeedLimit,
    Einbahnstrasse
}