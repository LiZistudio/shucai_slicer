pub struct StlAscii {
    facet: Facet,
}

impl StlAscii {
    pub fn new(path_stl_ascii: String) -> StlAscii {
        println!("模型路径:{}", path_stl_ascii);
        let facet = Facet::new();
        StlAscii { facet }
    }
    pub fn get_normal(self) -> (f32, f32, f32) {
        println!("得到该面的面法向");
        self.facet.normal
    }
}

pub struct Facet {
    normal: (f32, f32, f32),
    _point_a: (f32, f32, f32),
    _point_b: (f32, f32, f32),
    _point_c: (f32, f32, f32),
}

impl Facet {
    pub fn new() -> Facet {
        Facet {
            normal: (1.021323e+01, 1.021323e+01, 1.021323e+01),
            _point_a: (1.021323e+01, 1.021323e+01, 1.021323e+01),
            _point_b: (1.021323e+01, 1.021323e+01, 1.021323e+01),
            _point_c: (1.021323e+01, 1.021323e+01, 1.021323e+01),
        }
    }
}
