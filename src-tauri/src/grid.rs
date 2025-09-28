use rand::Rng;
use serde::Serialize;
use tauri::Position;

#[derive(Serialize, Clone)]
pub struct Grid {
    width: i32,
    height: i32,
    pub streets: Vec<Street>,
    pub agents: Vec<Agent>,
}

impl Grid {
    pub fn new(width: i32, height: i32) -> Self {
        Self{width, height, streets: vec![], agents: vec![]}
    }

    // pub fn populate_rng(&mut self, amount: i32) {
    //     for i in 0..amount {
    //         let x = rand::rng().random_range(0..self.width);
    //         let y = rand::rng().random_range(0..self.height);
    //         let point = Point::new(x, y);
    //         println!("Amount: {} - {}.{}", i, x, y);
    //         self.points.push(point);
    //     }
    // }

    // pub fn put(&mut self, x: i32, y: i32) {
    //     let point = Point::new(x, y);
    //     self.points.push(point);
    // }

    pub fn add_street(&mut self, street: Street) {
        self.streets.push(street);
    }
}

#[derive(Serialize, Clone)]
pub struct Point {
    x: i32,
    y: i32,
}

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self{x, y}
    }
}

#[derive(Serialize, Clone)]
pub struct Street {
    pub points: Vec<Point>,
}

#[derive(Serialize, Clone)]
pub struct Agent {
    pub position: Point,
}

impl Agent {
    pub fn go_to(&mut self, position: Point) {
        self.position = position;
    }
}






// use std::fmt;
// use serde::Serialize;
//
// impl fmt::Display for Grid {
//     fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
//         let mut grid = vec![vec!['.'; self.width as usize]; self.height as usize];
//
//         for point in &self.points {
//             if point.y >= 0 && point.y < self.height && point.x >= 0 && point.x < self.width {
//                 grid[point.y as usize][point.x as usize] = 'X';
//             }
//         }
//
//         for row in grid {
//             let line: String = row
//                 .into_iter()
//                 .map(|c| c.to_string())
//                 .collect::<Vec<String>>()
//                 .join(" ");
//             writeln!(f, "{}", line)?;
//         }
//
//         Ok(())
//     }
// }

