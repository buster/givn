//! Step definitions for the shared knowledge vault capability and its shared
//! knowledge-mode fixture vocabulary.

use std::path::Path;

use cucumber::{gherkin::Step, given};

use crate::common;
use crate::steps::GivnWorld;

pub(crate) fn write_valid_knowledge_vault(root: &Path) {
    let records: &[(&str, &str)] = &[
        (
            "knowledge/subdomains/SD-001.md",
            "---\nid: SD-001\ntype: Subdomain\ntitle: Terminbuchung\ndescription: Kernbereich für die Terminbuchung.\nowner: kokomo\nstatus: reviewed\nconfidence: confirmed\nkind: core\n---\nDer Kernbereich bündelt Terminverwaltung und Buchung.\n",
        ),
        (
            "knowledge/bounded-contexts/BC-001.md",
            "---\nid: BC-001\ntype: BoundedContext\ntitle: Terminverwaltung\ndescription: Verwaltet Termine und Buchungen.\nowner: kokomo\nstatus: reviewed\nconfidence: confirmed\nkind: internal\nsubdomain: \"[[SD-001]]\"\nresponsibility: Termine reservieren und verwalten\n---\nDie Terminverwaltung bündelt die Terminbuchung.\n",
        ),
        (
            "knowledge/actors/ACT-001.md",
            "---\nid: ACT-001\ntype: Actor\ntitle: Kundin\ndescription: Bucht Termine.\nowner: kokomo\nstatus: reviewed\nconfidence: confirmed\nactor_type: human\n---\nDie Kundin bucht Termine.\n",
        ),
        (
            "knowledge/terms/TERM-001.md",
            "---\nid: TERM-001\ntype: Term\ntitle: Termin\ndescription: Ein Zeitfenster für eine Dienstleistung.\nowner: shared\nstatus: reviewed\nconfidence: confirmed\ncontext: \"[[BC-001]]\"\nstates: [\"frei\", \"gebucht\"]\nsee_also: [\"[[TERM-002]]\"]\n---\nEin Termin ist ein reservierbares Zeitfenster.\n",
        ),
        (
            "knowledge/terms/TERM-002.md",
            "---\nid: TERM-002\ntype: Term\ntitle: Buchung\ndescription: Die Reservierung eines Termins.\nowner: shared\nstatus: reviewed\nconfidence: confirmed\ncontext: \"[[BC-001]]\"\nsee_also: [\"[[TERM-001]]\"]\n---\nEine Buchung reserviert einen Termin.\n",
        ),
        (
            "knowledge/personas/PER-001.md",
            "---\nid: PER-001\ntype: Persona\ntitle: Buchungskundin\ndescription: Kundin, die Termine online bucht.\nowner: shared\nstatus: reviewed\nconfidence: confirmed\nstakeholder_type: customer\nrole: Kundin\n---\nDie Buchungskundin bucht Termine.\n",
        ),
        (
            "knowledge/processes/PROC-001.md",
            "---\nid: PROC-001\ntype: Process\ntitle: Termin buchen\ndescription: Ablauf der Terminbuchung.\nowner: kokomo\nstatus: reviewed\nconfidence: confirmed\ncontext: \"[[BC-001]]\"\ntrigger: []\n---\nDer Prozess führt durch die Terminbuchung.\n",
        ),
        (
            "knowledge/commands/CMD-001.md",
            "---\nid: CMD-001\ntype: Command\ntitle: Termin buchen\ndescription: Kundin reserviert einen freien Termin.\nowner: kokomo\nstatus: reviewed\nconfidence: confirmed\nactor: \"[[ACT-001]]\"\nprocess: \"[[PROC-001]]\"\nproduces: [\"[[EV-001]]\"]\n---\nDie Kundin löst den Befehl aus.\n",
        ),
        (
            "knowledge/policies/POL-001.md",
            "---\nid: POL-001\ntype: Policy\ntitle: Buchung bestätigen\ndescription: Nach der Buchung wird eine Bestätigung erzeugt.\nowner: kokomo\nstatus: reviewed\nconfidence: assumed\nprocess: \"[[PROC-001]]\"\ntrigger: [\"[[EV-001]]\"]\nresult: [\"[[CMD-001]]\"]\n---\nDie Policy reagiert auf das Ereignis Termin gebucht.\n",
        ),
        (
            "knowledge/events/EV-001.md",
            "---\nid: EV-001\ntype: Event\ntitle: Termin gebucht\ndescription: Ein Termin wurde reserviert.\nowner: kokomo\nstatus: reviewed\nconfidence: confirmed\nprocess: \"[[PROC-001]]\"\ndata: [\"[[TERM-001]]\"]\n---\nDas Ereignis dokumentiert die Buchung.\n",
        ),
        (
            "knowledge/aggregates/AGG-001.md",
            "---\nid: AGG-001\ntype: Aggregate\ntitle: Termin\ndescription: Schützt die Verfügbarkeit eines Termins.\nowner: kokomo\nstatus: reviewed\nconfidence: confirmed\ncontext: \"[[BC-001]]\"\n---\nDas Aggregate schützt die Terminverfügbarkeit.\n",
        ),
        (
            "knowledge/rules/RULE-001.md",
            "---\nid: RULE-001\ntype: Rule\ntitle: Termin nicht doppelt buchen\ndescription: Ein Termin kann nur einmal gebucht werden.\nowner: kokomo\nstatus: reviewed\nconfidence: confirmed\ncontext: \"[[BC-001]]\"\nconstrains: [\"[[CMD-001]]\", \"[[AGG-001]]\", \"[[POL-001]]\"]\n---\nEin gebuchter Termin lehnt eine weitere Buchung ab.\n",
        ),
        (
            "knowledge/goals/GOAL-001.md",
            "---\nid: GOAL-001\ntype: Goal\ntitle: Terminbuchung beschleunigen\ndescription: Kundinnen buchen Termine ohne Rückfrage.\nowner: kokomo\nstatus: reviewed\nconfidence: confirmed\n---\nDie Terminbuchung soll schneller werden.\n",
        ),
        (
            "knowledge/milestones/MS-001.md",
            "---\nid: MS-001\ntype: Milestone\ntitle: MVP\ndescription: Erster Meilenstein der Terminbuchung.\nowner: kokomo\nstatus: reviewed\nconfidence: confirmed\ngoals: [\"[[GOAL-001]]\"]\n---\nDer Meilenstein liefert die grundlegende Terminbuchung.\n",
        ),
        (
            "knowledge/epics/EP-001.md",
            "---\nid: EP-001\ntype: Epic\ntitle: Terminbuchung im Alltag\ndescription: Bündelt die erste Terminbuchungs-Story.\nowner: kokomo\nstatus: reviewed\nconfidence: confirmed\ncontext: \"[[BC-001]]\"\ngoals: [\"[[GOAL-001]]\"]\n---\nDas Epic bündelt die erste Terminbuchungs-Story.\n",
        ),
        (
            "knowledge/stories/ST-001.md",
            "---\nid: ST-001\ntype: Story\ntitle: Einfache Terminbuchung\ndescription: Erste Story der Terminbuchung.\nowner: kokomo\nstatus: reviewed\nconfidence: confirmed\nepic: \"[[EP-001]]\"\nmilestone: \"[[MS-001]]\"\nprocesses: [\"[[PROC-001]]\"]\nrules: [\"[[RULE-001]]\"]\nsize: S\n---\n## Ziel und Wert\n\nDie Story umfasst die Buchung eines freien Termins.\n\n## UX-Hinweise\n\nDie Terminübersicht zeigt freie und gebuchte Termine.\n\n## Out of Scope und Annahmen\n\n- Weitere Stories desselben Epics: keine\n\n## Definition of Done\n\n- Alle Akzeptanzkriterien laufen grün.\n",
        ),
        (
            "knowledge/acceptance-criteria/AC-001.md",
            "---\nid: AC-001\ntype: AcceptanceCriterion\ntitle: Freier Termin wird gebucht\ndescription: Die Kundin bucht einen freien Termin erfolgreich.\nowner: kokomo\nstatus: reviewed\nconfidence: confirmed\nstory: \"[[ST-001]]\"\nverifies: [\"[[RULE-001]]\"]\nuses: [\"[[CMD-001]]\"]\n---\nEine Kundin bucht einen freien Termin.\n",
        ),
        (
            "knowledge/changes/CHG-001.md",
            "---\nid: CHG-001\ntype: Change\ntitle: Fixture change\ndescription: Ein Fixture-Change für den Vault.\nowner: givn\nstatus: draft\nconfidence: assumed\nchange_id: fixture-change\nimplements: []\n---\n",
        ),
        (
            "docs/arc42/03-context-and-scope.md",
            "# 3. Context and Scope\n\n## Bounded contexts\n\nDie fachlichen Grenzen liegen im Knowledge-Vault unter `knowledge/bounded-contexts/`.\n\n| ID | Bounded Context |\n|---|---|\n| BC-001 | Terminverwaltung |\n",
        ),
        (
            "knowledge/feedback/FB-001.md",
            "---\nid: FB-001\ntype: Feedback\ntitle: Vorschlag\ndescription: Givn schlägt eine Kokomo-Änderung vor.\nowner: givn\nstatus: open\nconfidence: assumed\ntargets: [\"[[ST-001]]\"]\nchange: \"[[CHG-001]]\"\nproposal: Konkreter Vorschlag.\n---\nEvidenz und Auswirkung.\n",
        ),
    ];
    for (relative, content) in records {
        let path = root.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create knowledge fixture directory");
        }
        std::fs::write(path, content).expect("write knowledge fixture record");
    }
}

#[given("a knowledge-enabled project with a valid knowledge vault")]
fn knowledge_enabled_project_with_valid_vault(world: &mut GivnWorld) {
    let env = common::make_init_root();
    let out = common::run_givn(&env, &["addons", "enable", "knowledge"]);
    assert!(
        out.status.success(),
        "givn addons enable knowledge failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    write_valid_knowledge_vault(&env.root());
    world.env = Some(env);
}

#[given("the project has a valid knowledge vault with the knowledge addon enabled")]
fn project_has_valid_knowledge_vault(world: &mut GivnWorld) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let out = common::run_givn(env, &["addons", "enable", "knowledge"]);
    assert!(
        out.status.success(),
        "givn addons enable knowledge failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    write_valid_knowledge_vault(&env.root());
}

#[given(regex = r#"^a knowledge record at "([^"]+)" with:$"#)]
fn knowledge_record_at(world: &mut GivnWorld, path: String, step: &Step) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let content = step
        .docstring
        .as_ref()
        .expect("docstring content for the knowledge record");
    let target = env.path(&path);
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).expect("create knowledge record directory");
    }
    let content = content.strip_prefix('\n').unwrap_or(content);
    std::fs::write(target, content).expect("write knowledge record");
}

#[given(regex = r#"^a Gherkin scenario tagged "(@[^"]+)" exists$"#)]
fn gherkin_scenario_tagged(world: &mut GivnWorld, tag: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let path = env.path("givn/specs/fixture/check-knowledge-base.feature");
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("create fixture feature directory");
    }
    let content = format!(
        "Feature: Fixture\n\n  {tag}\n  Scenario: Fixture scenario for {tag}\n    Given a fixture\n"
    );
    std::fs::write(path, content).expect("write tagged fixture feature");
}

#[given(regex = r#"^a shared knowledge persona record "([^"]+)" exists$"#)]
fn shared_knowledge_persona_exists(world: &mut GivnWorld, id: String) {
    let env = world
        .env
        .as_ref()
        .expect("a project root is required first");
    let path = env.path(&format!("knowledge/personas/{id}.md"));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("create knowledge persona directory");
    }
    let content = format!(
        "---\nid: {id}\ntype: Persona\ntitle: Shared Persona {id}\ndescription: Shared persona for the fixture.\nowner: shared\nstatus: reviewed\nconfidence: confirmed\nstakeholder_type: customer\nrole: Shared Role\n---\nShared persona {id}.\n"
    );
    std::fs::write(path, content).expect("write shared knowledge persona");
}
