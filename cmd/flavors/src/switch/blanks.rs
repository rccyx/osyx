use crate::{library::Flavor, notice, palette, places::Places};
use minijinja::Value as Blanks;
use std::collections::BTreeMap;

const TEXTURE: &str = "texture.glsl";

pub fn read(places: &Places, flavor: &Flavor) -> Blanks {
    let mut blanks = _colors(flavor);
    blanks.insert("flavor".to_owned(), flavor.name.clone());
    if let Some(wallpaper) = flavor.wallpaper() {
        blanks.insert(
            "wallpaper".to_owned(),
            wallpaper.display().to_string(),
        );
    }
    let texture = flavor.file(TEXTURE).unwrap_or_else(|| {
        places.shipped.flavors.join("cinnabar").join(TEXTURE)
    });
    blanks
        .insert("texture".to_owned(), texture.display().to_string());
    Blanks::from_pairs(blanks)
}

fn _colors(flavor: &Flavor) -> BTreeMap<String, String> {
    let colors =
        flavor.colors.iter().flat_map(|(section, colors)| {
            colors.as_table().into_iter().flatten().map(
                move |(key, color)| {
                    (format!("{section}_{key}"), color)
                },
            )
        });
    let mut blanks = BTreeMap::new();
    for (name, color) in colors {
        if !_is_name(&name) {
            notice::warn(&format!(
                "{name} is skipped, names can only have letters, \
                 numbers and _"
            ));
            continue;
        }
        let color = color.as_str().unwrap_or_default();
        let Some(rgb) = palette::rgb(color) else {
            notice::warn(&format!(
                "{name} is skipped, it isn't a color"
            ));
            continue;
        };
        let [_, red, green, blue] = rgb.to_be_bytes();
        blanks.insert(
            format!("{name}_rgb"),
            format!("{red}, {green}, {blue}"),
        );
        blanks.insert(
            format!("{name}_ansi"),
            format!("{red};{green};{blue}"),
        );
        let digits = color.trim_start_matches('#');
        blanks.insert(name, digits.to_owned());
    }
    blanks
}

// a dash would read as a minus inside a template
fn _is_name(name: &str) -> bool {
    name.bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}
