use crate::errors::MIDError;

pub(crate) fn get_mid_result() -> Result<String, MIDError> {
    let sources = [
        "/etc/machine-id",
        "/var/lib/dbus/machine-id",
        "/sys/class/dmi/id/product_uuid",
    ];

    let mut result = Vec::with_capacity(sources.len());

    for path in sources {
        if let Ok(content) = std::fs::read_to_string(path) {
            let clean = content.trim().to_lowercase().replace('-', "");
            if !clean.is_empty() {
                result.push(clean);
            }
        }
    }

    if result.is_empty() {
        return Err(MIDError::ResultMidError);
    }

    result.sort_unstable();
    result.dedup();

    Ok(result.join("|"))
}
