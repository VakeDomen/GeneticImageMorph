use image::{ImageBuffer, ImageReader, Rgb, RgbImage, imageops::overlay};

const GOAL_IMAGE_PATH: &str = "./resources/zucci.jpg";
const START_IMAGE_PATH: &str = "./resources/desert.jpeg";

fn main() {
    let start_image = ImageReader::open(START_IMAGE_PATH)
        .unwrap()
        .decode()
        .unwrap();

    let goal_image = ImageReader::open(GOAL_IMAGE_PATH)
        .unwrap()
        .decode()
        .unwrap();

    println!("H: {} W: {}", start_image.height(), start_image.width());
    println!("H: {} W: {}", goal_image.height(), goal_image.width());

    let max_width = u32::max(start_image.width(), goal_image.width());
    let max_height = u32::max(start_image.height(), goal_image.height());

    let mut padded_start_image = ImageBuffer::new(max_width, max_height);
    let mut padded_goal_image = ImageBuffer::new(max_width, max_height);

    let start_image = start_image.into_rgb8();
    let goal_image = goal_image.into_rgb8();

    overlay(&mut padded_start_image, &start_image, 0, 0);
    overlay(&mut padded_goal_image, &goal_image, 0, 0);

    println!(
        "H: {} W: {}",
        padded_start_image.height(),
        padded_start_image.width()
    );
    println!(
        "H: {} W: {}",
        padded_goal_image.height(),
        padded_goal_image.width()
    );

    fitness(padded_start_image, padded_goal_image);

    // let r = padded_start_image.save("./start.jpg");
    // println!("{:#?}", r);
    // let r = padded_goal_image.save("./goal.jpg");
    // println!("{:#?}", r);
}

fn fitness(image: ImageBuffer<Rgb<u8>, Vec<u8>>, target: ImageBuffer<Rgb<u8>, Vec<u8>>) -> u32 {
    assert_eq!(image.width(), target.width());
    assert_eq!(image.height(), target.height());

    let mut diff: u32 = 0;

    for w in 0..image.width() {
        for h in 0..image.height() {
            let Some(image_pixel) = image.get_pixel_checked(w, h) else {
                panic!("Image too small??");
            };
            let Some(target_pixel) = target.get_pixel_checked(w, h) else {
                panic!("Target too small??");
            };

            diff += image_pixel.0[0].abs_diff(target_pixel.0[0]) as u32;
            diff += image_pixel.0[1].abs_diff(target_pixel.0[1]) as u32;
            diff += image_pixel.0[2].abs_diff(target_pixel.0[2]) as u32;
        }
    }
    println!("diff: {}", diff);
    diff
}
