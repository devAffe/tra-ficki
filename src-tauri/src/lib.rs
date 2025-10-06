mod grid;
mod utils;

use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::str::FromStr;
use once_cell::sync::Lazy;
use std::sync::Mutex;
use serde_json::{from_str, from_value};
use tauri::{Emitter, Manager, Runtime};
use tauri::path::BaseDirectory;
use crate::grid::{Edge, HighwayType, Node};
// static GRID: Lazy<Mutex<Grid>> = Lazy::new(|| Mutex::new(Grid::new(100, 100)));

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let res_path = app.path().resolve("res/leinestrasse.json", BaseDirectory::Resource)?;
            // let res_path = app.path().resource_dir().unwrap().join("leinestrasse.json");
            // let res_path = PathBuf::from("src-tauri/res/leinestrasse.json");
            println!("Resolved Path: {:?}", res_path);
            println!("load json");

            let json = utils::load_json_from_file(res_path);

            if let Ok(leinestrasse_value) = json {
                let segments = leinestrasse_value["street_segments"].as_object().unwrap();
                let leinestrasse_nodes = leinestrasse_value["nodes"].as_object().unwrap();
                let leinestrasse_node_count = leinestrasse_value["node_count"].clone().as_u64().unwrap() as usize;

                // if let Some(leinestrasse) = leinestrasse_value.as_object() {

                let mut nodes = HashMap::<u64, Node>::new();
                let mut edges: Vec<Vec<Option<Edge>>> = vec![vec![None; leinestrasse_node_count]; leinestrasse_node_count];



                for (key, segment) in segments {
                    // println!("segment: {}", segment);

                    let nodes_of_segment = from_str::<Vec<u64>>(&segment["geometry"].to_string()).unwrap();
                    let len_of_sub_segments = from_str::<Vec<f32>>(&segment["len_segments_m"].to_string()).unwrap();
                    println!("\nlen of sub {:?}", len_of_sub_segments);

                    print!("            ");
                    for (index, node) in nodes_of_segment.iter().enumerate() {
                        nodes.insert(nodes.len() as u64, Node::new(node.clone()));

                        if index > 0 {
                            let mut edge = from_str::<Edge>(&segment.to_string()).unwrap().clone();
                            // println!("len: {} {:?}", index, len_of_sub_segments);
                            edge.set_len(len_of_sub_segments[index-1]);
                            print!("{}  ", len_of_sub_segments[index-1]);

                            edges[index - 1][index] = Some(edge);
                        }
                    }

                }
                for row in &edges {
                    for maybe_edge in row {
                        if let Some(edge) = maybe_edge {
                            println!("\nedge: {:?}", edge);
                        }
                    }
                }
                // print_2d_grid(&edges);
                // println!("nodes: {:?}", nodes)
            }
            // println!("json {}", leinestrasse_json.unwrap()["0"]);


            Ok(())
        })
        .invoke_handler(tauri::generate_handler![greet, /*get_grid, get_agents, start_agent*/])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn print_2d_grid<T>(grid: &Vec<Vec<Option<T>>>) {
    for row in grid {
        for cell in row {
            match cell {
                Some(_) => print!("x "),
                None => print!(". "),
            }
        }
        println!();
    }
}


// #[tauri::command]
// fn put_point_on_grid(coord: &str) -> Vec<Point> {
//
//     let parts: Vec<&str> = coord.split(".").collect();
//     let (x, y) = {(
//         parts[0].parse().unwrap(),
//         parts[1].parse().unwrap()
//     )};
//
//     let mut grid = GRID.lock().unwrap();
//
//     grid.put(x, y);
//     println!("{}", grid);
//     grid.clone().points
// }

// fn populate_grid(amount: i32) {
//     let mut grid = Grid::new(10, 10);
//     grid.populate_rng(amount);
//     println!("{}", grid);
// }

// #[tauri::command]
// fn get_grid() -> Grid {
//     GRID.lock().unwrap().clone()
// }
//
// #[tauri::command]
// fn get_agents() -> Vec<Agent> {
//     GRID.lock().unwrap().agents.clone()
// }
//
// #[tauri::command]
// async fn start_agent<R: Runtime>(window: tauri::Window<R>) {
//
//     let mut agent = Agent { position: Point::new(1, 1) };
//
//     // agent.go_to(Point::new(1, 4));
//     let street_points = GRID.lock().unwrap().streets[0].points.clone();
//     for i in 0..street_points.len() {
//         let new_pos = &street_points[i];
//         agent.go_to(new_pos.clone());
//
//         window.emit("move_agent", &agent).unwrap();
//         std::thread::sleep(std::time::Duration::from_millis(300));
//     }
// }
