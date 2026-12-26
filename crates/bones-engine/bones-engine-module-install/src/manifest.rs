/// A hosted update announcement: the newest available version, where to
/// download it, and the SHA-256 the download must match. The checksum is
/// required: without it nothing but TLS would vouch for the archive, so a
/// manifest that omits it is refused rather than installed unverified.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Manifest {
    pub version: String,
    pub url: String,
    pub sha256: String,
}

/// Parses a manifest from its JSON body. Manual field extraction rather than
/// `serde`'s derive macros, matching this workspace's existing
/// `serde_json::Value` convention (no other crate here pulls in `serde`
/// derive).
pub(crate) fn parse_manifest(body: &str) -> Result<Manifest, String> {
    let value: serde_json::Value = serde_json::from_str(body).map_err(|error| error.to_string())?;
    let version = value
        .get("version")
        .and_then(|v| v.as_str())
        .ok_or_else(|| String::from("manifest is missing a string \"version\""))?
        .to_string();
    let url = value
        .get("url")
        .and_then(|v| v.as_str())
        .ok_or_else(|| String::from("manifest is missing a string \"url\""))?
        .to_string();
    let sha256 = value
        .get("sha256")
        .and_then(|v| v.as_str())
        .ok_or_else(|| String::from("manifest is missing a string \"sha256\""))?
        .to_string();
    Ok(Manifest {
        version,
        url,
        sha256,
    })
}
