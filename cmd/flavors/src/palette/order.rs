use super::Palette;
use std::cmp::Ordering;

struct Color {
    neutral: bool,
    hue: f64,
    saturation: f64,
    lightness: f64,
}

pub(super) fn group(mut palettes: Vec<Palette>) -> Vec<Palette> {
    palettes.sort_by(_compare);
    palettes
}

fn _compare(left: &Palette, right: &Palette) -> Ordering {
    let left_color = _color(left);
    let right_color = _color(right);

    left_color
        .neutral
        .cmp(&right_color.neutral)
        .then_with(|| left_color.hue.total_cmp(&right_color.hue))
        .then_with(|| {
            right_color.saturation.total_cmp(&left_color.saturation)
        })
        .then_with(|| {
            left_color.lightness.total_cmp(&right_color.lightness)
        })
        .then_with(|| left.name.cmp(&right.name))
}

fn _color(palette: &Palette) -> Color {
    let Some(rgb) = palette.colors.first().copied() else {
        return Color {
            neutral: true,
            hue: 0.0,
            saturation: 0.0,
            lightness: 0.0,
        };
    };

    let red = (rgb >> 16) & 0xff;
    let green = (rgb >> 8) & 0xff;
    let blue = rgb & 0xff;

    let maximum = red.max(green).max(blue);
    let minimum = red.min(green).min(blue);
    let delta = f64::from(maximum.saturating_sub(minimum));
    let hue = if maximum == minimum {
        0.0
    } else {
        let sector = if maximum == red {
            (f64::from(green) - f64::from(blue)) / delta
        } else if maximum == green {
            2.0 + (f64::from(blue) - f64::from(red)) / delta
        } else {
            4.0 + (f64::from(red) - f64::from(green)) / delta
        };

        sector.rem_euclid(6.0) * 60.0
    };

    let saturation = if maximum == 0 {
        0.0
    } else {
        delta / f64::from(maximum)
    };

    let lightness = (f64::from(maximum) + f64::from(minimum)) / 510.0;

    Color {
        neutral: saturation < 0.08,
        hue,
        saturation,
        lightness,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette(name: &str, rgb: u32) -> Palette {
        Palette {
            name: name.to_owned(),
            colors: vec![rgb],
        }
    }

    #[test]
    fn similar_dominant_colors_are_adjacent() {
        let palettes = vec![
            palette("blue", 0x0042_68C7),
            palette("red", 0x00D6_5A4A),
            palette("rust", 0x00C9_5847),
        ];

        let grouped = group(palettes);

        let adjacent = grouped.windows(2).any(|pair| {
            matches!(
                pair,
                [left, right]
                    if (left.name == "red" && right.name == "rust")
                        || (left.name == "rust" && right.name == "red")
            )
        });

        assert!(adjacent);
    }
}
