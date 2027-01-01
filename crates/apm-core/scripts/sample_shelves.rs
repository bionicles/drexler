//! Four splits, as in apm-geom's shelf test. Save outer volumes and
//! runs of material letters along x. A dot is empty space.
//! Compile against apm-geom and its apm-core and glam dependencies,
//! then run in apm-core/src/twin. Keep geometry out of the core dependency tree.
use apm_core::material::MATERIALS;
use apm_geom::Product;
use glam::UVec3;
fn main() {
    const SIDE: u32 = 3u32.pow(4);
    const INNER: u32 = SIDE / 3;
    let car = Product::catalogue()[0]();
    let mut grid = String::new();
    for v in car.grid.cells() {
        grid.push_str(&format!("{} ", car.grid.cell(v).size().element_product()));
    }
    grid.pop();
    grid.push('\n');
    for z in 0..SIDE {
        for y in 0..SIDE {
            let mut prev = ' ';
            let mut count = 0;
            for x in 0..SIDE {
                let v = UVec3::new(x, y, z);
                let outer = car.grid.cell(v / INNER);
                let p = outer.min + ((v % INNER).as_vec3() + 0.5) * (outer.size() / INNER as f32);
                let kind = car.solids.iter().find(|s| s.shape.distance(p) < 0.).map_or('.', |s| {
                    let k = s.paint_at(p) as usize;
                    (b'A' + if k < MATERIALS.len() { k as u8 } else { 0 }) as char
                });
                if prev != kind && count > 0 {
                    grid.push_str(&format!("{count}{prev}"));
                    count = 0;
                }
                prev = kind;
                count += 1;
            }
            grid.push_str(&format!("{count}{prev}\n"));
        }
    }
    std::fs::write("car.rle", grid).unwrap();
}
