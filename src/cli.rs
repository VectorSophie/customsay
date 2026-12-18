use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "customsay")]
#[command(
    about = "A customizable CLI program like cowsay - create your own animated ASCII art character from any GIF!"
)]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Character preset to use (see `presets`); default: the frames built in by setup.sh
    #[arg(long, global = true, value_name = "NAME", conflicts_with = "frames")]
    pub preset: Option<String>,

    /// Load frame_NNN.txt files from DIR at runtime instead of a preset
    #[arg(long, global = true, value_name = "DIR")]
    pub frames: Option<PathBuf>,
}

#[derive(Subcommand, Debug, PartialEq, Eq)]
pub enum Commands {
    /// Display your character saying the provided text
    Say {
        /// The text for your character to say
        text: String,
    },

    /// Display an animated version of your character
    Animate {
        /// Optional text for your character to say
        text: Option<String>,
    },

    /// List available presets and whether their frames are available
    Presets,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;
    use clap::error::ErrorKind;

    fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(std::iter::once("customsay").chain(args.iter().copied()))
    }

    fn err_kind(args: &[&str]) -> ErrorKind {
        parse(args).unwrap_err().kind()
    }

    #[test]
    fn clap_definition_is_valid() {
        Cli::command().debug_assert();
    }

    // Regression tests for the interface that existed before presets.

    #[test]
    fn say_takes_one_required_text() {
        let cli = parse(&["say", "hello world"]).unwrap();
        assert_eq!(cli.command, Commands::Say { text: "hello world".into() });
        assert_eq!(cli.preset, None);
        assert_eq!(cli.frames, None);
        assert_eq!(err_kind(&["say"]), ErrorKind::MissingRequiredArgument);
        assert_eq!(err_kind(&["say", "a", "b"]), ErrorKind::UnknownArgument);
    }

    #[test]
    fn animate_text_is_optional() {
        assert_eq!(parse(&["animate"]).unwrap().command, Commands::Animate { text: None });
        assert_eq!(
            parse(&["animate", "hi"]).unwrap().command,
            Commands::Animate { text: Some("hi".into()) }
        );
        assert_eq!(err_kind(&["animate", "a", "b"]), ErrorKind::UnknownArgument);
    }

    #[test]
    fn subcommand_is_required() {
        assert_eq!(
            err_kind(&[]),
            ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
        );
    }

    #[test]
    fn help_and_version_flags() {
        for args in [&["--help"][..], &["-h"], &["say", "--help"], &["animate", "-h"]] {
            assert_eq!(err_kind(args), ErrorKind::DisplayHelp, "{args:?}");
        }
        for args in [&["--version"][..], &["-V"]] {
            assert_eq!(err_kind(args), ErrorKind::DisplayVersion, "{args:?}");
        }
        assert_eq!(err_kind(&["help", "say"]), ErrorKind::DisplayHelp);
    }

    #[test]
    fn unknown_flags_rejected() {
        assert_eq!(err_kind(&["--bogus"]), ErrorKind::UnknownArgument);
        assert_eq!(err_kind(&["say", "--bogus", "x"]), ErrorKind::UnknownArgument);
    }

    #[test]
    fn text_starting_with_dash_after_separator() {
        assert_eq!(
            parse(&["say", "--", "-x-"]).unwrap().command,
            Commands::Say { text: "-x-".into() }
        );
    }

    // New options.

    #[test]
    fn preset_option_is_global() {
        for args in [&["--preset", "yisang", "say", "hi"][..], &["say", "hi", "--preset", "yisang"]] {
            let cli = parse(args).unwrap();
            assert_eq!(cli.preset.as_deref(), Some("yisang"));
            assert_eq!(cli.command, Commands::Say { text: "hi".into() });
        }
        let cli = parse(&["animate", "--preset=yisang"]).unwrap();
        assert_eq!(cli.preset.as_deref(), Some("yisang"));
        assert_eq!(cli.command, Commands::Animate { text: None });
    }

    #[test]
    fn frames_option_and_conflict() {
        let cli = parse(&["animate", "--frames", "/tmp/f"]).unwrap();
        assert_eq!(cli.frames, Some(PathBuf::from("/tmp/f")));
        assert_eq!(
            err_kind(&["--preset", "yisang", "--frames", "/tmp/f", "animate"]),
            ErrorKind::ArgumentConflict
        );
    }

    #[test]
    fn presets_subcommand() {
        assert_eq!(parse(&["presets"]).unwrap().command, Commands::Presets);
    }
}
