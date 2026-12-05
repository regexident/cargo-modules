#[macro_use]
mod util;

mod help {
    test_cmd!(
        args: "orphans \
                --help",
        success: true,
        color_mode: ColorMode::Plain,
        project: smoke
    );
}

mod colors {
    mod plain {
        test_cmd!(
            args: "orphans",
            success: false,
            color_mode: ColorMode::Plain,
            project: orphans
        );
    }

    mod ansi {
        test_cmd!(
            args: "orphans",
            success: false,
            color_mode: ColorMode::Ansi,
            project: orphans
        );
    }

    mod truecolor {
        test_cmd!(
            args: "orphans",
            success: false,
            color_mode: ColorMode::TrueColor,
            project: orphans
        );
    }
}

mod no_orphans {
    test_cmd!(
        args: "orphans",
        success: true,
        color_mode: ColorMode::Plain,
        project: no_orphans
    );
}

mod orphans {
    test_cmd!(
        args: "orphans",
        success: false,
        color_mode: ColorMode::Plain,
        project: orphans
    );
}

mod underscore_names {
    test_cmd!(
        args: "orphans",
        success: false,
        color_mode: ColorMode::Plain,
        project: orphan_underscores
    );
}

#[test]
fn member_manifest_selects_package() {
    let run = |args: &[&str], success| {
        let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
        util::output(util::cmd("member_manifest_workspace", args.iter()), success)
    };

    run(&["orphans", "--manifest-path", "member/Cargo.toml"], true);

    // A virtual workspace manifest or the default directory still needs --package.
    for args in [
        vec!["orphans", "--manifest-path", "Cargo.toml"],
        vec!["orphans"],
    ] {
        let (_, stderr) = run(&args, false);
        assert!(
            stderr.contains("Multiple packages present in workspace"),
            "{stderr}"
        );
    }

    // An explicit package still takes precedence over the member manifest.
    let (stdout, _) = run(
        &[
            "structure",
            "--manifest-path",
            "member/Cargo.toml",
            "--package",
            "other",
        ],
        true,
    );
    assert!(stdout.contains("other_only"), "{stdout}");
}
