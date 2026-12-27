use super::Secret;
use std::error::Error;

type Outcome = Result<(), Box<dyn Error>>;

#[test]
fn codes_expire_exactly_at_the_step_boundary() -> Outcome {
    let secret = Secret::decode("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ")?;
    for (time, digits, remaining) in
        [(59, "287082", 1), (60, "359152", 30)]
    {
        let code = secret.code(time)?;
        assert_eq!(code.digits.as_str(), digits);
        assert_eq!(code.remaining, remaining);
    }
    Ok(())
}

// RFC 6238 appendix B, SHA-1 rows, the last 6 of each 8 digit code
#[test]
fn rfc_6238_vectors_match() -> Outcome {
    let secret = Secret::decode("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ")?;
    let vectors = [
        (59, "287082"),
        (1_111_111_109, "081804"),
        (1_111_111_111, "050471"),
        (1_234_567_890, "005924"),
        (2_000_000_000, "279037"),
        (20_000_000_000, "353130"),
    ];
    for (time, digits) in vectors {
        assert_eq!(secret.code(time)?.digits.as_str(), digits);
    }
    Ok(())
}

#[test]
fn padded_secrets_decode_like_unpadded_ones() -> Outcome {
    let plain = Secret::decode("JBSWY3DPEHPK3PXP")?.code(59)?;
    let padded = Secret::decode("JBSWY3DPEHPK3PXP====")?.code(59)?;
    assert_eq!(plain.digits.as_str(), padded.digits.as_str());
    Ok(())
}

#[test]
fn pasted_secrets_accept_spacing_and_lowercase() -> Outcome {
    let plain = Secret::decode("JBSWY3DPEHPK3PXP")?.code(59)?;
    let pasted = Secret::decode("jbsw y3dp-ehpk 3pxp\n")?.code(59)?;
    assert_eq!(plain.digits.as_str(), pasted.digits.as_str());
    Ok(())
}

#[test]
fn invalid_secret_errors_never_include_secret_characters() -> Outcome
{
    let input = "private-seed-invalid!";
    let error = Secret::decode(input)
        .err()
        .ok_or("invalid secret was accepted")?;
    assert_eq!(error.to_string(), "invalid Base32 secret");
    assert!(!format!("{error:#}").contains(input));
    Ok(())
}
