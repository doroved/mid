use crate::AdditionalData;
use crate::errors::MIDError;
use crate::utils::run_shell_command;

pub(crate) fn get_mid_result() -> Result<String, MIDError> {
    let system_profiler_output = run_shell_command(
        "system_profiler",
        ["SPHardwareDataType", "SPSecureElementDataType"],
    )?;

    let targets = [
        "model number",
        "serial number",
        "hardware uuid",
        // If running on macOS ARM through Rosetta, then "Provisioning UDID" == "Hardware UUID", OTHERWISE it is a unique value. Run `bash ./test_rosetta.sh` on check_rosetta branch
        // "provisioning udid",
        // After upgrading to macos 15 Sequoia, this changed. For example, was n5b2m00417820000, became n5b2m004c7ed0000
        // "platform id",
        "seid",
    ];

    let combined_string = process_output(&system_profiler_output, &targets);

    if combined_string.is_empty() {
        return Err(MIDError::ResultMidError);
    }

    Ok(combined_string)
}

fn process_output(output_str: &str, targets: &[&str]) -> String {
    let output_lower = output_str.to_lowercase();
    let mut result = Vec::with_capacity(targets.len());

    for target in targets {
        for line in output_lower.lines() {
            if line.contains(target)
                && let Some((_, value)) = line.split_once(':')
                && !value.contains(':')
            {
                let value = value.trim();
                if !value.is_empty() {
                    result.push(value);
                }
            }
        }
    }

    result.join("|")
}

impl Default for AdditionalData {
    fn default() -> Self {
        Self::new()
    }
}

impl AdditionalData {
    pub fn new() -> Self {
        Self::try_new().expect("Failed to retrieve additional macOS data")
    }

    pub(crate) fn try_new() -> Result<Self, MIDError> {
        let username = run_shell_command("whoami", [] as [&str; 0])?
            .trim()
            .to_string();
        let sysctl_data = Self::sysctl_data()?;
        let mut sysctl_lines = sysctl_data.trim().lines();

        let hostname = sysctl_lines
            .next()
            .ok_or(MIDError::ResultMidError)?
            .to_string();
        let os_version = sysctl_lines
            .next()
            .ok_or(MIDError::ResultMidError)?
            .to_string();
        let chip = sysctl_lines
            .next()
            .ok_or(MIDError::ResultMidError)?
            .to_string();
        let memsize_bytes: u64 = sysctl_lines
            .next()
            .ok_or(MIDError::ResultMidError)?
            .parse()
            .map_err(|_| MIDError::ResultMidError)?;
        let cpu_core_count: u8 = sysctl_lines
            .next()
            .ok_or(MIDError::ResultMidError)?
            .parse()
            .map_err(|_| MIDError::ResultMidError)?;

        let model_name = Self::model_name()?;
        let os_name = Self::os_name_from_version(&os_version);
        let os_full = format!("{os_name} {os_version}");
        let chip_short = Self::format_chip_name(&chip);
        let memsize = Self::bytes_to_gigabytes(memsize_bytes);
        let languages = Self::languages()?;

        Ok(Self {
            username,
            hostname,
            model_name,
            os_name,
            os_version,
            os_full,
            chip,
            chip_short,
            memsize,
            cpu_core_count,
            languages,
        })
    }

    fn sysctl_data() -> Result<String, MIDError> {
        run_shell_command(
            "sysctl",
            [
                "-n",
                "kern.hostname",
                "kern.osproductversion",
                "machdep.cpu.brand_string",
                "hw.memsize",
                "hw.ncpu",
            ],
        )
    }

    fn languages() -> Result<Vec<String>, MIDError> {
        let defaults_output = run_shell_command("defaults", ["read", "-g", "AppleLanguages"])?;
        Ok(Self::extract_languages(&defaults_output))
    }

    // https://support.apple.com/en-us/109033
    // The previous method of determining the operating system name does not work in macOS 26.x
    fn os_name_from_version(version: &str) -> String {
        if version.is_empty() {
            return "Unknown".to_string();
        }

        let versions = [
            ("27.", "Golden Gate"),
            ("26.", "Tahoe"),
            ("15.", "Sequoia"),
            ("14.", "Sonoma"),
            ("13.", "Ventura"),
            ("12.", "Monterey"),
            ("11.", "Big Sur"),
            ("10.15.", "Catalina"),
            ("10.14.", "Mojave"),
            ("10.13.", "High Sierra"),
            ("10.12.", "Sierra"),
        ];

        for (prefix, name) in versions {
            if version.starts_with(prefix) {
                return name.to_string();
            }
        }

        "Unknown".to_string()
    }

    fn bytes_to_gigabytes(bytes: u64) -> u8 {
        u8::try_from(bytes / (1024 * 1024 * 1024)).unwrap_or(u8::MAX)
    }

    fn extract_languages(input: &str) -> Vec<String> {
        input
            .replace(['(', ')', ' ', '\n', '"'], "")
            .split(',')
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect()
    }

    fn model_name() -> Result<String, MIDError> {
        let output = run_shell_command("system_profiler", ["SPHardwareDataType"])?;

        output
            .lines()
            .find(|line| line.contains("Model Name"))
            .and_then(|line| line.split_once(':'))
            .map(|(_, value)| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .ok_or(MIDError::ResultMidError)
    }

    fn format_chip_name(chip: &str) -> String {
        let chip_lower = chip.to_lowercase();

        match chip_lower.as_str() {
            c if c.contains("apple") => c.replace("apple", "").trim().to_string(),
            c if c.contains("intel") => "Intel".to_string(),
            _ => chip_lower,
        }
    }
}

pub(crate) fn get_additional_data() -> Result<AdditionalData, MIDError> {
    AdditionalData::try_new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_output() {
        let sample = "\
Hardware:

    Hardware Overview:

      Model Name: MacBook Pro
      Model Identifier: MacBookPro18,3
      Model Number: MKGP3RU/A
      Chip: Apple M1 Pro
      Serial Number (system): C02ABC123DEF
      Hardware UUID: 00000000-1111-2222-3333-444444444444
      Provisioning UDID: 00006000-0012345678901234

Secure Element:

    Secure Element Info:

      SEID: 04567890ABCDEF
      Extra: foo:bar
";
        let targets = ["model number", "serial number", "hardware uuid", "seid"];
        assert_eq!(
            process_output(sample, &targets),
            "mkgp3ru/a|c02abc123def|00000000-1111-2222-3333-444444444444|04567890abcdef"
        );
    }

    #[test]
    fn test_process_output_ignores_multiple_colons_and_empty() {
        let sample = "Model Number: a:b\nSerial Number:   \nHardware UUID: ABC-123\n";
        let targets = ["model number", "serial number", "hardware uuid"];
        assert_eq!(process_output(sample, &targets), "abc-123");
    }

    #[test]
    fn test_extract_languages() {
        let raw = "(\n    \"ru-RU\",\n    \"en-US\"\n)\n";
        assert_eq!(
            AdditionalData::extract_languages(raw),
            vec!["ru-RU".to_string(), "en-US".to_string()]
        );
        assert!(AdditionalData::extract_languages("").is_empty());
    }

    #[test]
    fn test_format_chip_name() {
        assert_eq!(AdditionalData::format_chip_name("Apple M1 Pro"), "m1 pro");
        assert_eq!(
            AdditionalData::format_chip_name("Intel(R) Core(TM) i9"),
            "Intel"
        );
        assert_eq!(AdditionalData::format_chip_name("Custom CPU"), "custom cpu");
    }

    #[test]
    fn test_os_name_from_version() {
        assert_eq!(AdditionalData::os_name_from_version("27.3.1"), "Golden Gate");
        assert_eq!(AdditionalData::os_name_from_version("26.0"), "Tahoe");
        assert_eq!(AdditionalData::os_name_from_version("15.7"), "Sequoia");
        assert_eq!(AdditionalData::os_name_from_version(""), "Unknown");
        assert_eq!(AdditionalData::os_name_from_version("99.0"), "Unknown");
    }

    #[test]
    fn test_bytes_to_gigabytes() {
        assert_eq!(AdditionalData::bytes_to_gigabytes(16 * 1024 * 1024 * 1024), 16);
        assert_eq!(
            AdditionalData::bytes_to_gigabytes(512 * 1024 * 1024 * 1024),
            u8::MAX
        );
    }
}
