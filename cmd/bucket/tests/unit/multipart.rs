use super::part_bytes;

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn twenty_gib_upload_uses_bounded_parts() -> Outcome {
    let size = 20_u64 * 1024 * 1024 * 1024;
    let part = part_bytes(size)?;
    assert_eq!(part, 64 * 1024 * 1024);
    assert_eq!(size.div_ceil(part), 320);
    Ok(())
}

#[test]
fn multipart_sizing_stays_within_service_limits() -> Outcome {
    for size in [1_u64 << 40, 20_u64 << 40, 48_u64 << 40] {
        let part = part_bytes(size)?;
        assert!(size.div_ceil(part) <= 10_000);
        assert!(part <= 5_u64 << 30);
    }
    Ok(())
}

#[test]
fn oversized_file_exceeds_multipart_capacity() {
    assert!(part_bytes(u64::MAX).is_err());
}
