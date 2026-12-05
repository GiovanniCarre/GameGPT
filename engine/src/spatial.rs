//! Spatial index for proximity queries on map formations.
//! A query returns a sorted superset of the indices inside the radius: callers keep
//! their exact distance test, so results and summation order match a full scan.
use std::collections::HashMap;
use crate::operations::Point;

const CELL_DEGREES:f64=1.;
const LON_CELLS:i32=(360./CELL_DEGREES) as i32;
const EARTH_KM:f64=6371.;

#[derive(Default)]
pub struct Grid{cells:HashMap<(i32,i32),Vec<usize>>}

fn key(p:Point)->(i32,i32){
    (((p[0]+180.).rem_euclid(360.)/CELL_DEGREES).floor() as i32%LON_CELLS,(p[1]/CELL_DEGREES).floor() as i32)
}

impl Grid{
    pub fn new(points:impl IntoIterator<Item=(usize,Point)>)->Self{
        let mut grid=Grid::default();
        for (index,point) in points{grid.insert(index,point);}
        grid
    }
    pub fn insert(&mut self,index:usize,point:Point){self.cells.entry(key(point)).or_default().push(index);}
    pub fn remove(&mut self,index:usize,point:Point){
        if let Some(cell)=self.cells.get_mut(&key(point)){if let Some(at)=cell.iter().position(|v|*v==index){cell.swap_remove(at);}}
    }
    pub fn relocate(&mut self,index:usize,from:Point,to:Point){
        if key(from)!=key(to){self.remove(index,from);self.insert(index,to);}
    }
    /// Every index whose point may lie within `radius_km` of `p`, sorted ascending.
    pub fn near(&self,p:Point,radius_km:f64)->Vec<usize>{
        // Generous margin: the bounding box must never miss a point the exact test accepts.
        let angle=(radius_km*1.01+1.)/EARTH_KM;
        let lat=p[1].to_radians();
        let (lat_min,lat_max)=(lat-angle,lat+angle);
        let half_lon=if lat_max>=std::f64::consts::FRAC_PI_2-1e-9||lat_min<=-std::f64::consts::FRAC_PI_2+1e-9{f64::INFINITY}
            else{(angle.sin()/lat.cos()).min(1.).asin().to_degrees()};
        let row_min=(lat_min.to_degrees().max(-90.)/CELL_DEGREES).floor() as i32;
        let row_max=(lat_max.to_degrees().min(90.)/CELL_DEGREES).floor() as i32;
        let columns:Vec<i32>=if half_lon>=179.{(0..LON_CELLS).collect()}else{
            let start=((p[0]-half_lon+180.)/CELL_DEGREES).floor() as i32;
            let end=((p[0]+half_lon+180.)/CELL_DEGREES).floor() as i32;
            let mut columns:Vec<i32>=(start..=end).map(|c|c.rem_euclid(LON_CELLS)).collect();
            columns.sort_unstable();columns.dedup();columns
        };
        let mut found=vec![];
        for row in row_min..=row_max{for column in &columns{if let Some(cell)=self.cells.get(&(*column,row)){found.extend_from_slice(cell);}}}
        found.sort_unstable();found.dedup();
        found
    }
}
