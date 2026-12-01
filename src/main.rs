use std::fs::File;

mod shucai_slicer_lib;

fn main() {
    let stl_acsii_model_file = File::open("cube.stl");
    let file = match stl_acsii_model_file {
        Ok(file) => file,
        Err(error) => {
            eprintln!("{}", error);
            return;
        }
    };
    println!("{:?}", file);
    let path_model = String::from("This is a STL model.");
    let model_stl_ascii = shucai_slicer_lib::stl_parse::StlAscii::new(path_model);
    let result = model_stl_ascii.get_normal();
    println!("{:?}", result);
}
