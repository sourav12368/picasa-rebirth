use exif::{In, Reader, Tag, Value};
use std::fs::{self, File};
use std::io::BufReader;
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct ImageMetadata {
    pub file_name: String,
    pub file_size_bytes: u64,
    pub width: u32,
    pub height: u32,
    pub date_taken: String,
    pub time_taken: String,
    pub gps_lat_lon: Option<(f64, f64)>,
    pub entries: Vec<(String, String)>,
}

pub fn format_file_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}

pub fn read_metadata(path: &Path, width: u32, height: u32) -> ImageMetadata {
    let mut meta = ImageMetadata {
        file_name: path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default(),
        width,
        height,
        ..Default::default()
    };

    if let Ok(md) = fs::metadata(path) {
        meta.file_size_bytes = md.len();
    }

    meta.entries.push(("Filename".into(), meta.file_name.clone()));
    meta.entries
        .push(("Path".into(), path.to_string_lossy().to_string()));
    meta.entries
        .push(("Pixel dimensions".into(), format!("{width} x {height}")));
    meta.entries
        .push(("File size".into(), format_file_size(meta.file_size_bytes)));

    let Ok(file) = File::open(path) else {
        return meta;
    };
    let mut buf = BufReader::new(file);
    let Ok(exif_data) = Reader::new().read_from_container(&mut buf) else {
        return meta;
    };

    if let Some(f) = exif_data.get_field(Tag::DateTimeOriginal, In::PRIMARY) {
        let s = f.display_value().with_unit(&exif_data).to_string();
        let parts: Vec<&str> = s.split_whitespace().collect();
        if !parts.is_empty() {
            meta.date_taken = parts[0].replace(':', "-");
        }
        if parts.len() > 1 {
            meta.time_taken = parts[1].to_string();
        }
    }

    meta.gps_lat_lon = extract_gps(&exif_data);
    if let Some((lat, lon)) = meta.gps_lat_lon {
        meta.entries
            .push(("GPS Coordinates".into(), format!("{lat:.6}, {lon:.6}")));
    }

    for field in exif_data.fields() {
        let tag_name = format!("{}", field.tag);
        let val = field.display_value().with_unit(&exif_data).to_string();
        if !val.is_empty() {
            meta.entries.push((tag_name, val));
        }
    }

    meta
}

fn extract_gps(exif_data: &exif::Exif) -> Option<(f64, f64)> {
    let lat_f = exif_data.get_field(Tag::GPSLatitude, In::PRIMARY)?;
    let lat_ref = exif_data.get_field(Tag::GPSLatitudeRef, In::PRIMARY)?;
    let lon_f = exif_data.get_field(Tag::GPSLongitude, In::PRIMARY)?;
    let lon_ref = exif_data.get_field(Tag::GPSLongitudeRef, In::PRIMARY)?;

    let lat = dms_to_deg(&lat_f.value)?;
    let lon = dms_to_deg(&lon_f.value)?;

    let lat_sign = if lat_ref.display_value().to_string().contains('S') {
        -1.0
    } else {
        1.0
    };
    let lon_sign = if lon_ref.display_value().to_string().contains('W') {
        -1.0
    } else {
        1.0
    };

    Some((lat * lat_sign, lon * lon_sign))
}

fn dms_to_deg(val: &Value) -> Option<f64> {
    if let Value::Rational(v) = val {
        if v.len() >= 3 && v[0].denom != 0 && v[1].denom != 0 && v[2].denom != 0 {
            let d = v[0].num as f64 / v[0].denom as f64;
            let m = v[1].num as f64 / v[1].denom as f64;
            let s = v[2].num as f64 / v[2].denom as f64;
            return Some(d + m / 60.0 + s / 3600.0);
        }
    }
    None
}
