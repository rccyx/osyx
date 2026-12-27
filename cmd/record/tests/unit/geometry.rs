use super::*;

type Outcome = Result<(), Box<dyn std::error::Error>>;

fn _rect(text: &str) -> Result<Rect, Box<dyn std::error::Error>> {
    let (position, size) = text.split_once(' ').ok_or("no size")?;
    let (x, y) = position.split_once(',').ok_or("no y")?;
    let (width, height) = size.split_once('x').ok_or("no height")?;
    Ok(Rect {
        x: x.parse()?,
        y: y.parse()?,
        size: Size {
            width: width.parse()?,
            height: height.parse()?,
        },
    })
}

#[test]
fn maps_negative_fractionally_scaled_output() -> Outcome {
    let logical = _rect("-1920,0 1920x1080")?;
    let region = _rect("-1820,100 200x200")?;
    let pixels = region.pixels(Mapping {
        logical,
        pixels: Size {
            width: 2880,
            height: 1620,
        },
    })?;
    assert_eq!(pixels, _rect("150,150 300x300")?);
    Ok(())
}

#[test]
fn never_upscales() -> Outcome {
    let size = Size {
        width: 640,
        height: 360,
    };
    assert_eq!(size.fit_height(Some(1080))?, size);
    Ok(())
}

#[test]
fn downscales_keeping_the_aspect_ratio() -> Outcome {
    let size = Size {
        width: 640,
        height: 360,
    };
    let fitted = size.fit_height(Some(180))?;
    assert_eq!(
        fitted,
        Size {
            width: 320,
            height: 180
        }
    );
    Ok(())
}

#[test]
fn rejects_cross_output_region() -> Outcome {
    let output = _rect("0,0 1920x1080")?;
    assert!(!output.contains(_rect("1800,0 300x200")?));
    Ok(())
}

#[test]
fn mapping_a_cross_output_region_names_the_monitor_boundary()
-> Outcome {
    let region = _rect("1800,0 300x200")?;
    let mapped = region.pixels(Mapping {
        logical: _rect("0,0 1920x1080")?,
        pixels: Size {
            width: 3840,
            height: 2160,
        },
    });
    assert!(matches!(mapped, Err(Error::CrossesMonitors)));
    Ok(())
}
