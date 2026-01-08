use image::{DynamicImage, GenericImage, GenericImageView, Rgb, Rgba, RgbImage};

fn seuillage(img: &DynamicImage, low: Rgba<u8>, high: Rgba<u8>) -> DynamicImage {
    let (w, h) = img.dimensions();
    let mut out = DynamicImage::new_rgba8(w, h);
    let luma = img.to_luma8();
    for y in 0..h {
        for x in 0..w {
            let brightness = luma.get_pixel(x, y)[0];
            let color = if brightness > 128 { high } else { low };
            out.put_pixel(x, y, color);
        }
    }
    out
}

fn aleatoire(img: &DynamicImage, low: Rgba<u8>, high: Rgba<u8>) -> DynamicImage {
    let (w, h) = img.dimensions();
    let mut out = DynamicImage::new_rgba8(w, h);
    let luma = img.to_luma8();
    for y in 0..h {
        for x in 0..w {
            let threshold: u8 = rand::random(); 
            let color = if luma.get_pixel(x, y)[0] > threshold { high } else { low };
            out.put_pixel(x, y, color);
        }
    }
    out
}

fn generer_bayer(n: u32) -> (Vec<f32>, u32) {
    if n == 0 { return (vec![0.0], 1); }
    let (prec, t_prec) = generer_bayer(n - 1);
    let t = t_prec * 2;
    let mut mat = vec![0.0; (t * t) as usize];
    for y in 0..t_prec {
        for x in 0..t_prec {
            let v = prec[(y * t_prec + x) as usize];
            mat[(y * t + x) as usize] = 4.0 * v;
            mat[(y * t + (x + t_prec)) as usize] = 4.0 * v + 2.0;
            mat[((y + t_prec) * t + x) as usize] = 4.0 * v + 3.0;
            mat[((y + t_prec) * t + (x + t_prec)) as usize] = 4.0 * v + 1.0;
        }
    }
    (mat, t)
}


fn bayer(img: &DynamicImage, ordre: u32, low: Rgba<u8>, high: Rgba<u8>) -> DynamicImage {
    let (w, h) = img.dimensions();
    let mut out = DynamicImage::new_rgba8(w, h);
    let (mat, t) = generer_bayer(ordre);
    let luma = img.to_luma8();
    let d = (t * t) as f32;
    for y in 0..h {
        for x in 0..w {
            let brightness = luma.get_pixel(x, y)[0] as f32 / 255.0;
            let threshold = mat[((y % t) * t + (x % t)) as usize] / d;
            let color = if brightness > threshold { high } else { low };
            out.put_pixel(x, y, color);
        }
    }
    out
}


//TP partie 2
//Palette de couleurs
fn distance_rgb(c1: Rgb<u8>, c2: Rgb<u8>) -> f32 {
    let dr = (c1[0] as f32 - c2[0] as f32).powi(2);
    let dg = (c1[1] as f32 - c2[1] as f32).powi(2);
    let db = (c1[2] as f32 - c2[2] as f32).powi(2);
    (dr + dg + db).sqrt()
}

fn trouver_plus_proche(pixel: Rgb<u8>, palette: &[Rgb<u8>]) -> Rgb<u8> {
    if palette.is_empty() { return pixel; } 

    palette.iter()
        .min_by(|&&a, &&b| {
            distance_rgb(pixel, a).partial_cmp(&distance_rgb(pixel, b)).unwrap()
        })
        .cloned()
        .unwrap()
}

fn generer_palette(img: &DynamicImage, palette: &[Rgb<u8>]) -> RgbImage {
    //avec ça je gère la palette vide
    let rgb_img = img.to_rgb8();
    if palette.is_empty() {
        return rgb_img;
    }

    let mut res_palette = RgbImage::new(img.width(), img.height());
        for (x, y, px) in img.to_rgb8().enumerate_pixels() {
            res_palette.put_pixel(x, y, trouver_plus_proche(*px, &palette));
    }
    res_palette
}

//Diffusion d'erreur
fn diffuser_erreur(img: &mut RgbImage, x: u32, y: u32, erreur: [f32; 3], coeff: f32) {
    let (width, height) = img.dimensions();
    if x < width && y < height {
        let p = img.get_pixel_mut(x, y);
        for i in 0..3 {
            p[i] = (p[i] as f32 + erreur[i] * coeff).clamp(0.0, 255.0) as u8;
        }
    }
}

fn main() {
    let input_path = "./src/1295367.jpg"; 
    let img = image::open(input_path).expect("Impossible d'ouvrir l'image");

    let palette: Vec<Rgb<u8>> = vec![
        Rgb([0, 0, 0]),       // noir
        Rgb([255, 255, 255]), // blanc
        Rgb([255, 0, 0]),     // rouge
        Rgb([0, 255, 0]),     // vert
        Rgb([0, 0, 255]),     // bleu
        Rgb([255, 255, 0]),   // jaune
        Rgb([255, 0, 255]),   // magenta
        Rgb([0, 255, 255]),   // cyan
    ];

    let palette_vide: Vec<Rgb<u8>> = vec![];

    if img.width() > 32 && img.height() > 52 {
        println!("Couleur au pixel (32, 52) : {:?}", img.get_pixel(32, 52));
    }

    let noir = Rgba([0, 0, 0, 255]);
    let blanc = Rgba([255, 255, 255, 255]);

    let res_seuillage = seuillage(&img, noir, blanc);
    res_seuillage.save("seuillage.png").unwrap();

    let res_aleatoire = aleatoire(&img, noir, blanc);
    res_aleatoire.save("aleatoire.png").unwrap();

    let res_bayer = bayer(&img, 3, noir, blanc);
    res_bayer.save("bayer.png").unwrap();

    let res_palette = generer_palette(&img, &palette);
    res_palette.save("palette.png").unwrap();

    //ici je test une palette vide
    let res_palette_vide = generer_palette(&img, &palette_vide);
    res_palette_vide.save("palette_vide.png").unwrap();
}