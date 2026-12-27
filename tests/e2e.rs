use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use bankai_cli::{Application, Cli};
use bankai_core::{Bump, Package, Project};
use clap::Parser;

mod fakes;

use fakes::{BumpDryRunFake, MixedVersionFake, PublishDryRunFake, ReleaseFake};

fn project(version: &str) -> Project {
    Project::new(
        PathBuf::from("Cargo.toml"),
        vec![Package {
            name: "app".to_owned(),
            version: version.to_owned(),
            manifest_path: PathBuf::from("Cargo.toml"),
            publish: true,
            internal_dependencies: Vec::new(),
        }],
    )
}

fn mixed_version_project() -> Project {
    Project::new(
        PathBuf::from("Cargo.toml"),
        vec![
            Package {
                name: "app".to_owned(),
                version: "1.0.0".to_owned(),
                manifest_path: PathBuf::from("app/Cargo.toml"),
                publish: true,
                internal_dependencies: Vec::new(),
            },
            Package {
                name: "core".to_owned(),
                version: "1.1.0".to_owned(),
                manifest_path: PathBuf::from("core/Cargo.toml"),
                publish: true,
                internal_dependencies: Vec::new(),
            },
        ],
    )
}

#[test]
fn bump_dry_run_parses_and_routes_a_patch_plan_without_writing() {
    let bumped = Rc::new(RefCell::new(Vec::new()));
    let updates = Rc::new(RefCell::new(Vec::new()));
    let publishes = Rc::new(RefCell::new(Vec::new()));
    let fake = BumpDryRunFake {
        project: project("1.0.0"),
        bumped: Rc::clone(&bumped),
        updates: Rc::clone(&updates),
        publishes: Rc::clone(&publishes),
    };
    let cli = Cli::try_parse_from(["bankai", "--dry-run", "bump", "minor"]).unwrap();

    Application::new(fake)
        .run(cli, Path::new("fixture"))
        .unwrap();

    assert_eq!(*bumped.borrow(), vec![("1.0.0".to_owned(), Bump::Minor)]);
    assert!(updates.borrow().is_empty());
    assert!(publishes.borrow().is_empty());
}

#[test]
fn release_updates_then_re_discovers_and_publishes_the_new_project() {
    let updates = Rc::new(RefCell::new(Vec::new()));
    let publishes = Rc::new(RefCell::new(Vec::new()));
    let fake = ReleaseFake {
        projects: RefCell::new(vec![project("1.0.0"), project("2.0.0")]),
        updates: Rc::clone(&updates),
        publishes: Rc::clone(&publishes),
    };
    let cli = Cli::try_parse_from(["bankai", "release", "--version", "2.0.0"]).unwrap();

    Application::new(fake)
        .run(cli, Path::new("fixture"))
        .unwrap();

    assert_eq!(*updates.borrow(), vec!["2.0.0".to_owned()]);
    assert_eq!(*publishes.borrow(), vec![("2.0.0".to_owned(), false)]);
}

#[test]
fn publish_dry_run_routes_the_discovered_project_without_mutation() {
    let publishes = Rc::new(RefCell::new(Vec::new()));
    let fake = PublishDryRunFake {
        project: project("1.0.0"),
        publishes: Rc::clone(&publishes),
    };
    let cli = Cli::try_parse_from(["bankai", "--dry-run", "publish"]).unwrap();

    Application::new(fake)
        .run(cli, Path::new("fixture"))
        .unwrap();

    assert_eq!(*publishes.borrow(), vec![("app".to_owned(), true)]);
}

#[test]
fn implicit_bump_rejects_mixed_versions_without_side_effects() {
    let bumped = Rc::new(RefCell::new(Vec::new()));
    let updates = Rc::new(RefCell::new(Vec::new()));
    let publishes = Rc::new(RefCell::new(Vec::new()));
    let fake = MixedVersionFake {
        project: mixed_version_project(),
        bumped: Rc::clone(&bumped),
        updates: Rc::clone(&updates),
        publishes: Rc::clone(&publishes),
    };
    let cli = Cli::try_parse_from(["bankai", "bump", "minor"]).unwrap();

    let error = Application::new(fake)
        .run(cli, Path::new("fixture"))
        .unwrap_err();

    assert!(error.to_string().contains("inconsistent package versions"));
    assert!(bumped.borrow().is_empty());
    assert!(updates.borrow().is_empty());
    assert!(publishes.borrow().is_empty());
}
