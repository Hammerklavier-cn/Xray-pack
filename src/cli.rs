use std::{fmt::Display, path::PathBuf, sync::LazyLock};

use clap::{Args as ClapArgs, Parser, Subcommand, ValueEnum};

pub static ROOT: LazyLock<PathBuf> =
    LazyLock::new(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

#[derive(Debug, Parser)]
#[command(
    author,
    version,
    about,
    long_about = "\
Script to build and package Xray-core.

Xray-core will be compiled and packaged as `Xray-{version}-{arch}-{system}.zip`. \
You can install the package with the official installation script from <https://github.com/XTLS/Xray-install/raw/main/install-release.sh>.

There are several options to maximize the performance of Xray-core:
+ `GOAMD64`, `GO386`, `GOARM`, `GOARM64`, etc. environment variables: Specify the microarchitecture of the CPU.
+ `GOEXPERIMENT` environment variable: Specify the experimental features of the Go compiler.
    `jsonv2`, `newinliner` might improve performance.
+ `CGO_ENABLED` environment variable: Specify whether to enable CGO. `CGO_ENABLED=0` is recommended for better performance. \
    Note that this programme will override `go env CGO_ENABLED` and set `CGO_ENABLED=0` unless you specify it manually.
+ `--gcflags`: Specify the `-gcflags` for the Go compiler. Default to `all:-l=4`, maximizing inline optimization.\
"
)]
pub struct Args {
    #[command(flatten)]
    pub path_options: PathOptions,

    /// To build xray or v2ray
    #[command(subcommand)]
    pub target: CompileTarget,

    #[command(flatten)]
    pub go_target: GoTarget,

    #[command(flatten)]
    pub download_options: DownloadOptions,

    #[arg(short, long, default_value_t = false, help = "Enable verbose output")]
    pub verbose: bool,
}

#[derive(Debug, Subcommand)]
pub enum CompileTarget {
    Xray {
        #[command(flatten)]
        compile_options: XrayCompileOptions,

        #[arg(
            long,
            help = "Specify xray version (tag or branch)",
            default_value = "main"
        )]
        xray_version: String,
    },
    V2ray {
        #[command(flatten)]
        compile_options: V2rayCompileOptions,

        #[arg(
            long,
            help = "Specify v2ray version (tag or branch)",
            default_value = "master"
        )]
        v2ray_version: String,
    },
}

impl Display for CompileTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CompileTarget::Xray { .. } => write!(f, "Xray-core"),
            CompileTarget::V2ray { .. } => write!(f, "v2ray-core"),
        }
    }
}

impl CompileTarget {
    const XRAY_CORE_REPO: &'static str = "https://github.com/XTLS/Xray-core.git";
    const V2RAY_CORE_REPO: &'static str = "https://github.com/v2fly/v2ray-core.git";

    pub fn repo_url(&self) -> &'static str {
        match self {
            CompileTarget::Xray { .. } => Self::XRAY_CORE_REPO,
            CompileTarget::V2ray { .. } => Self::V2RAY_CORE_REPO,
        }
    }

    /// Short name of the core, used for the binary and artifact names.
    pub fn core_name(&self) -> &'static str {
        match self {
            CompileTarget::Xray { .. } => "xray",
            CompileTarget::V2ray { .. } => "v2ray",
        }
    }

    pub fn repo_version(&self) -> &str {
        match self {
            CompileTarget::V2ray { v2ray_version, .. } => v2ray_version,
            CompileTarget::Xray { xray_version, .. } => xray_version,
        }
    }

    pub fn gcflags(&self) -> &str {
        match self {
            CompileTarget::V2ray {
                compile_options, ..
            } => &compile_options.gcflags,
            CompileTarget::Xray {
                compile_options, ..
            } => &compile_options.gcflags,
        }
    }

    pub fn ldflags(&self) -> Option<&str> {
        match self {
            CompileTarget::V2ray {
                compile_options, ..
            } => compile_options.ldflags.as_deref(),
            CompileTarget::Xray {
                compile_options, ..
            } => compile_options.ldflags.as_deref(),
        }
    }

    /// Name of the compiled binary for the given `GOOS`.
    pub fn binary_name(&self, goos: &str) -> String {
        if goos.eq_ignore_ascii_case("windows") {
            format!("{}.exe", self.core_name())
        } else {
            self.core_name().to_string()
        }
    }

    /// Base name of the packaged archive, without the extension.
    pub fn artifact_stem(&self, goos: &str, goarch: &str) -> String {
        format!(
            "{}-{}-{goarch}-{goos}",
            self.core_name(),
            sanitize_component(self.repo_version())
        )
    }
}

/// Make a user-provided version safe to use as a single path component.
///
/// Versions may be branch names such as `release/1.8`, which would otherwise
/// create an unintended sub-directory (or fail) when used in an output path.
pub fn sanitize_component(value: &str) -> String {
    let mut sanitized = String::with_capacity(value.len());
    let mut previous_was_dash = false;

    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-') {
            sanitized.push(ch);
            previous_was_dash = false;
        } else if !previous_was_dash {
            sanitized.push('-');
            previous_was_dash = true;
        }
    }

    let sanitized = sanitized.trim_matches(|c| c == '-' || c == '.');

    if sanitized.is_empty() {
        "unknown".to_string()
    } else {
        sanitized.to_string()
    }
}

#[derive(Debug, ClapArgs)]
pub struct PathOptions {
    #[arg(
        short = 's',
        long,
        help = "Build Xray-core from source code. The repository will be cloned into a temporary directory.",
        default_value_t = false,
        conflicts_with = "source_path"
    )]
    pub from_source: bool,

    #[arg(
        short = 'p',
        long,
        help = "Path to the source code directory.",
        conflicts_with = "from_source",
        default_value_os_t = (*ROOT).clone()
    )]
    pub source_path: PathBuf,

    #[arg(
        short = 'o',
        long,
        help = "Output destination directory.",
        default_value = "dist"
    )]
    pub output_path: PathBuf,
}

#[derive(Debug, ClapArgs)]
pub struct XrayCompileOptions {
    #[arg(long, help = "-gcflags for Go compiler", default_value = "all:-l=4")]
    pub gcflags: String,

    #[arg(
        long,
        help = "-ldflags for Go compiler. \
                Default is `-X github.com/xtls/xray-core/core.build=${COMMID} -s -w -buildid=`, \
                with `COMMID` being the commit hash of the source code."
    )]
    pub ldflags: Option<String>,
}

#[derive(Debug, ClapArgs)]
pub struct V2rayCompileOptions {
    #[arg(
        long,
        help = "-gcflags for Go compiler.",
        long_help = "-gcflags for Go compiler. \
                     Note that the default value of v2ray's official release is to leave it empty. \
                     However, inline is highly recommended for better performance.",
        default_value = "all:-l=4"
    )]
    pub gcflags: String,

    #[arg(
        long,
        help = "-ldflags for Go compiler. \
                Default is `-s -w -buildid=`."
    )]
    pub ldflags: Option<String>,
}

#[derive(Debug, ClapArgs)]
pub struct GoTarget {
    #[arg(
        long,
        help = "Specify GOOS for the Go compiler. This will override `GOOS` and `go env GOOS` values.",
        default_value = "linux"
    )]
    pub goos: String,

    #[arg(
        long,
        help = "Specify GOARCH for the Go compiler. This will override `GOARCH` and `go env GOARCH` values.",
        default_value = "amd64"
    )]
    pub goarch: String,
}

#[derive(Debug, ClapArgs)]
pub struct DownloadOptions {
    #[arg(
        long,
        help = "Specify region for geo files",
        default_value = "china-mainland"
    )]
    pub region: Region,
}

/// Three main restricted regions.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Region {
    ChinaMainland,
    Russia,
    Iran,
}

impl Region {
    /// Returns the URL for downloading the geoip and geodat files for the region.
    /// Add `geoip.dat` and `geosite.dat` to the URL for downloading.
    pub fn url(&self) -> &'static str {
        match self {
            Region::ChinaMainland => {
                "https://raw.githubusercontent.com/Loyalsoldier/v2ray-rules-dat/release/"
            }
            Region::Russia => {
                "https://raw.githubusercontent.com/runetfreedom/russia-v2ray-rules-dat/release/"
            }
            Region::Iran => {
                "https://raw.githubusercontent.com/Chocolate4U/Iran-v2ray-rules/release/"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn xray(version: &str) -> CompileTarget {
        CompileTarget::Xray {
            compile_options: XrayCompileOptions {
                gcflags: "all:-l=4".to_string(),
                ldflags: None,
            },
            xray_version: version.to_string(),
        }
    }

    #[test]
    fn sanitizes_versions_into_a_single_path_component() {
        assert_eq!(sanitize_component("main"), "main");
        assert_eq!(sanitize_component("v1.8.0"), "v1.8.0");
        assert_eq!(sanitize_component("release/v1.8"), "release-v1.8");
        assert_eq!(sanitize_component("feature//new core"), "feature-new-core");
        assert_eq!(sanitize_component("../etc/passwd"), "etc-passwd");
        assert_eq!(sanitize_component(".."), "unknown");
        assert_eq!(sanitize_component(""), "unknown");
    }

    #[test]
    fn builds_artifact_names() {
        assert_eq!(
            xray("v1.8.0").artifact_stem("linux", "amd64"),
            "xray-v1.8.0-amd64-linux"
        );
        assert_eq!(
            xray("release/1.8").artifact_stem("windows", "arm64"),
            "xray-release-1.8-arm64-windows"
        );
        assert_eq!(xray("main").binary_name("windows"), "xray.exe");
        assert_eq!(xray("main").binary_name("linux"), "xray");
    }

    #[test]
    fn region_urls_end_with_a_slash() {
        for region in [Region::ChinaMainland, Region::Russia, Region::Iran] {
            assert!(region.url().ends_with('/'));
            assert!(region.url().starts_with("https://"));
        }
    }
}
