mod grid;
mod osm;

use grid::Grid;
use grid::Point;
use once_cell::sync::Lazy;
use std::sync::Mutex;
use tauri::{Emitter, Runtime};
use crate::grid::Node;
use crate::grid::Agent;
use crate::grid::Street;

// static GRID: Lazy<Mutex<Grid>> = Lazy::new(|| Mutex::new(Grid::new(100, 100)));

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {


    // GRID.lock().unwrap().add_street(
    let mut street1 = Street::new();
    let mut street2 = Street::new();

    street1.add_nodes(vec![
        Node::new(0, Point::new(1, 1)),
        Node::new(1, Point::new(1, 4)),
        Node::new(2, Point::new(3, 5)),
        Node::new(3, Point::new(5, 6)),
        Node::new(4, Point::new(6, 9)),
        Node::new(5, Point::new(8, 15)),
        Node::new(6, Point::new(10, 20)),
        Node::new(7, Point::new(11, 22)),
        Node::new(8, Point::new(15, 24)),
        Node::new(9, Point::new(20, 26)),
        Node::new(10, Point::new(30, 30)),
        Node::new(11, Point::new(40, 34)),
        Node::new(12, Point::new(45, 36)),
        Node::new(13, Point::new(48, 38)),
        Node::new(14, Point::new(50, 40)),
        Node::new(15, Point::new(52, 44)),
        Node::new(16, Point::new(55, 48)),
        Node::new(17, Point::new(60, 55)),
        Node::new(18, Point::new(65, 63)),
        Node::new(19, Point::new(71, 70)),
        Node::new(20, Point::new(73, 74)),
        Node::new(21, Point::new(74, 79)),
        Node::new(22, Point::new(74, 81)),
        Node::new(23, Point::new(74, 86)),
        Node::new(24, Point::new(75, 91)),
        Node::new(25, Point::new(77, 95)),
    ]);

    street2.add_nodes(vec![
        Node::new(26, Point::new(30, 30)),
        Node::new(27, Point::new(34, 35)),
        Node::new(28, Point::new(36, 39)),
        Node::new(29, Point::new(37, 44)),
        Node::new(30, Point::new(37, 49)),
        Node::new(31, Point::new(36, 53)),
        Node::new(32, Point::new(34, 56)),
        Node::new(33, Point::new(32, 57)),
        Node::new(34, Point::new(30, 59)),
        Node::new(35, Point::new(28, 62)),
        Node::new(36, Point::new(27, 66)),
        Node::new(37, Point::new(28, 69)),
        Node::new(38, Point::new(29, 70)),
        Node::new(39, Point::new(31, 71)),
        Node::new(40, Point::new(34, 72)),
        Node::new(41, Point::new(38, 73)),
        Node::new(42, Point::new(44, 74)),
        Node::new(43, Point::new(52, 75)),
        Node::new(44, Point::new(56, 76)),
        Node::new(45, Point::new(60, 78)),
        Node::new(46, Point::new(64, 80)),
        Node::new(47, Point::new(69, 81)),
        Node::new(48, Point::new(73, 81)),
        Node::new(49, Point::new(74, 81)),
        Node::new(49, Point::new(74, 85)),
    ]);

    let mut grid = Grid::new();
    grid.add_street(street1);
    grid.add_street(street2);

    grid.setup_edges_vector();

    for i in 0..grid.edges.len() + 2 {
        if i >= 2 {
            print!("{}", ( i - 2 ) % 10);
        } else {
            print!(" ");
        }
    }
    println!("");
    for (i, x) in grid.edges.iter().enumerate() {
        print!("{} ", i % 10);
        for y in x {
            if y.is_some() {
                print!("X");
            } else {
                print!(".");
            }
        }
        println!("");
    }
    // print!("grid {:?}", grid.edges);

    // print_2d_grid(&grid.edges);
    // for col in &grid.edges {
    //     for cell in col {
    //         print!("{}", cell);
    //     }
    // }

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, /*get_grid, get_agents, start_agent*/])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// fn print_2d_grid<T>(grid: &Vec<Vec<T>>>) {
//     for row in grid {
//         for cell in row {
//             match cell {
//                 Some(_) => print!("x "),
//                 None => print!(". "),
//             }
//         }
//         println!();
//     }
// }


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
