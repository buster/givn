//! Step definitions for the `visual-tokens` capability.

use cucumber::{given, then};

use crate::common;
use crate::steps::GivnWorld;
use crate::steps::visual_contract_support as support;

fn declared_web_base(world: &mut GivnWorld) -> &common::TestEnv {
    let env = common::make_init_root();
    support::replace_config_declaration(&env, "user-interfaces: [web]");
    world.env = Some(env);
    world.env.as_ref().expect("project env was just set")
}

fn write_contract_without_tokens(env: &common::TestEnv) {
    support::write_design_system(&env.root());
    let references = vec![
        "reader/360x780--default.png",
        "reader/1920x1080--default.png",
    ];
    support::write_screen_description(
        &env.root(),
        "reader",
        &support::screen_description("reader", &references),
    );
    for reference in &references {
        support::write_canonical_for_size(&env.root(), reference);
    }
}

#[given("a declared web project without `docs/design/tokens.json`")]
fn declared_web_without_tokens(world: &mut GivnWorld) {
    let env = declared_web_base(world);
    write_contract_without_tokens(env);
}

#[given("a declared web project without `docs/design/design-system.md`")]
fn declared_web_without_design_system(world: &mut GivnWorld) {
    let env = declared_web_base(world);
    support::write_tokens(&env.root(), &support::tokens_document(true, false));
    let references = vec![
        "reader/360x780--default.png",
        "reader/1920x1080--default.png",
    ];
    support::write_screen_description(
        &env.root(),
        "reader",
        &support::screen_description("reader", &references),
    );
    for reference in &references {
        support::write_canonical_for_size(&env.root(), reference);
    }
}

fn mutated_tokens(defect: &str) -> String {
    if defect == "invalid JSON" {
        return "{ not valid json".to_string();
    }
    if defect == "a top-level JSON array" {
        return "[]".to_string();
    }
    let mut document: serde_json::Value =
        serde_json::from_str(&support::tokens_document(true, false))
            .expect("parse valid tokens document");
    match defect {
        "a colour value \"not-a-color\"" => {
            document["color"]["surface"] = serde_json::json!("not-a-color");
        }
        "a five-digit colour value" => {
            document["color"]["surface"] = serde_json::json!("#12345");
        }
        "a non-hex colour value" => {
            document["color"]["surface"] = serde_json::json!("#ggg");
        }
        "a colour object that is a string" => {
            document["color"] = serde_json::json!("red");
        }
        "no color key" => {
            document
                .as_object_mut()
                .expect("tokens object")
                .remove("color");
        }
        "a spacing value that is not an array" => {
            document["spacing"] = serde_json::json!(4);
        }
        "a negative spacing value" => {
            document["spacing"] = serde_json::json!([-4, 8, 12, 16]);
        }
        "a typography value that is not an array" => {
            document["typography"] = serde_json::json!(14);
        }
        "a zero typography value" => {
            document["typography"] = serde_json::json!([0, 14, 16, 20]);
        }
        "motion without a reduced_motion value" => {
            document["motion"]
                .as_object_mut()
                .expect("motion object")
                .remove("reduced_motion");
        }
        "no motion key" => {
            document
                .as_object_mut()
                .expect("tokens object")
                .remove("motion");
        }
        "an empty reduced_motion value" => {
            document["motion"]["reduced_motion"] = serde_json::json!("");
        }
        "a contrast value that is not an array" => {
            document["contrast"] = serde_json::json!(4.5);
        }
        "a contrast entry that is not an object" => {
            document["contrast"] = serde_json::json!(["bad"]);
        }
        "a contrast entry missing fields" => {
            document["contrast"] = serde_json::json!([{"foreground": "text"}]);
        }
        "a non-positive contrast minimum" => {
            document["contrast"][0]["minimum"] = serde_json::json!(0);
        }
        "an unknown contrast foreground role" => {
            document["contrast"][0]["foreground"] = serde_json::json!("ghost");
        }
        "an unknown contrast background role" => {
            document["contrast"][0]["background"] = serde_json::json!("ghost");
        }
        "a contrast pair below its threshold" => {
            document["color"]["text"] = serde_json::json!("#ffffff");
        }
        "a screen_capture_sizes value that is not an object" => {
            document["screen_capture_sizes"] = serde_json::json!([]);
        }
        "an unknown screen capture interface" => {
            document["screen_capture_sizes"] = serde_json::json!({"desktop": ["1920x1080"]});
        }
        "a web screen capture size that is not an array" => {
            document["screen_capture_sizes"] = serde_json::json!({"web": "1920x1080"});
        }
        "a numeric screen capture size" => {
            document["screen_capture_sizes"] = serde_json::json!({"web": [123]});
        }
        "a screen capture size \"wide\"" => {
            document["screen_capture_sizes"]["web"] = serde_json::json!(["wide"]);
        }
        "a screen capture size \"0x24\"" => {
            document["screen_capture_sizes"]["web"] = serde_json::json!(["0x24"]);
        }
        "a screen capture size \"x24\"" => {
            document["screen_capture_sizes"]["web"] = serde_json::json!(["x24"]);
        }
        "a screen capture size \"024x24\"" => {
            document["screen_capture_sizes"]["web"] = serde_json::json!(["024x24"]);
        }
        other => panic!("unknown token defect example: {other}"),
    }
    serde_json::to_string_pretty(&document).expect("serialize defective tokens")
}

#[given(
    regex = r#"^a declared web project whose tokens file contains "(.*)" and whose tokens bytes are recorded$"#
)]
fn declared_web_with_token_defect(world: &mut GivnWorld, defect: String) {
    let env = common::make_init_root();
    support::write_complete_visual_contract(&env, true, false);
    support::write_tokens(&env.root(), &mutated_tokens(&defect));
    world.visual_contract.recorded_tokens_bytes =
        Some(std::fs::read(env.path("docs/design/tokens.json")).expect("read tokens bytes"));
    world.env = Some(env);
}

#[then("the tokens bytes equal the recorded bytes")]
fn tokens_bytes_equal_recorded(world: &mut GivnWorld) {
    let env = support::env(world);
    let recorded = world
        .visual_contract
        .recorded_tokens_bytes
        .clone()
        .expect("no recorded docs/design/tokens.json bytes");
    let actual =
        std::fs::read(env.path("docs/design/tokens.json")).expect("read docs/design/tokens.json");
    assert_eq!(
        actual,
        recorded,
        "the refused tokens validation rewrote docs/design/tokens.json:\n{}",
        String::from_utf8_lossy(&actual)
    );
}

#[given(
    regex = r#"^a declared web project whose tokens declare only the screen capture size "([^"]+)" for web$"#
)]
fn declared_web_with_only_size(world: &mut GivnWorld, size: String) {
    let env = declared_web_base(world);
    let mut document: serde_json::Value =
        serde_json::from_str(&support::tokens_document(true, false))
            .expect("parse valid tokens document");
    document["screen_capture_sizes"] = serde_json::json!({"web": [size]});
    support::write_tokens(
        &env.root(),
        &serde_json::to_string_pretty(&document).expect("serialize tokens"),
    );
    support::write_design_system(&env.root());
    let reference = format!("reader/{size}--default.png");
    support::write_screen_description(
        &env.root(),
        "reader",
        &support::screen_description("reader", &[reference.as_str()]),
    );
    support::write_canonical_for_size(&env.root(), &reference);
}

fn tui_tokens_for_cells(cells: &str) -> serde_json::Value {
    let pixels = match cells {
        "80x24" => "800x480",
        "120x40" => "1200x800",
        _ => "800x480",
    };
    serde_json::json!({"tui": [{"cells": cells, "pixels": pixels}]})
}

fn mutated_tui_tokens(defect: &str) -> String {
    let mut document: serde_json::Value =
        serde_json::from_str(&support::tokens_document(false, true))
            .expect("parse valid tokens document");
    match defect {
        "a tui screen capture size that is a string" => {
            document["screen_capture_sizes"] = serde_json::json!({"tui": ["80x24"]});
        }
        "a tui screen capture size missing pixels" => {
            document["screen_capture_sizes"] = serde_json::json!({"tui": [{"cells": "80x24"}]});
        }
        "a tui screen capture size missing cells" => {
            document["screen_capture_sizes"] = serde_json::json!({"tui": [{"pixels": "800x480"}]});
        }
        "a tui screen capture size with invalid cells \"80wide\"" => {
            document["screen_capture_sizes"] =
                serde_json::json!({"tui": [{"cells": "80wide", "pixels": "800x480"}]});
        }
        "a tui screen capture size with zero pixels" => {
            document["screen_capture_sizes"] =
                serde_json::json!({"tui": [{"cells": "80x24", "pixels": "0x480"}]});
        }
        "a tui screen capture size with an unknown field" => {
            document["screen_capture_sizes"] =
                serde_json::json!({"tui": [{"cells": "80x24", "pixels": "800x480", "zoom": 2}]});
        }
        other => panic!("unknown TUI token defect example: {other}"),
    }
    serde_json::to_string_pretty(&document).expect("serialize defective tokens")
}

#[given(
    regex = r#"^a declared tui project whose tokens file contains "(.*)" and whose tokens bytes are recorded$"#
)]
fn declared_tui_with_token_defect(world: &mut GivnWorld, defect: String) {
    let env = common::make_init_root();
    support::write_complete_visual_contract(&env, false, true);
    support::write_tokens(&env.root(), &mutated_tui_tokens(&defect));
    world.visual_contract.recorded_tokens_bytes =
        Some(std::fs::read(env.path("docs/design/tokens.json")).expect("read tokens bytes"));
    world.env = Some(env);
}

#[given(
    regex = r#"^a declared tui project whose tokens declare only the screen capture size "([^"]+)" for tui$"#
)]
fn declared_tui_with_only_size(world: &mut GivnWorld, size: String) {
    let env = common::make_init_root();
    support::replace_config_declaration(&env, "user-interfaces: [tui]");
    let mut document: serde_json::Value =
        serde_json::from_str(&support::tokens_document(false, true))
            .expect("parse valid tokens document");
    document["screen_capture_sizes"] = tui_tokens_for_cells(&size);
    support::write_tokens(
        &env.root(),
        &serde_json::to_string_pretty(&document).expect("serialize tokens"),
    );
    support::write_design_system(&env.root());
    let reference = format!("reader/{size}--default.png");
    support::write_screen_description(
        &env.root(),
        "reader",
        &support::screen_description("reader", &[reference.as_str()]),
    );
    support::write_canonical_for_size(&env.root(), &reference);
    world.env = Some(env);
}
