//! Headless tests for the formula helper (batch 21), aligned with IronCalc's
//! `FormulaHelper` + `formulaCompletion.ts` (argument context wins over the
//! name list; the catalogue supplies signatures, prose and examples).
//!
//! Run: cargo test --test formula_helper

use rds_excel::app::{AppView, HelperState};
use rds_excel::formula_helper;
use gpui_kit::TestAppContext;

fn list_state(view: &AppView) -> Option<(Vec<String>, String, usize, usize)> {
    match view.formula_helper_state() {
        Some(HelperState::List {
            names,
            prefix,
            selected,
            replace_from,
        }) => Some((names, prefix, selected, replace_from)),
        _ => None,
    }
}

fn detail_state(view: &AppView) -> Option<(String, usize, bool)> {
    match view.formula_helper_state() {
        Some(HelperState::Detail {
            name,
            active,
            collapsed,
        }) => Some((name, active, collapsed)),
        _ => None,
    }
}

/// Typing a partial name lists candidates; accepting one rewrites only the
/// typed prefix (the leading `=` stays put).
#[gpui_kit::test]
fn name_list_narrows_and_accepts(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));

    cx.update(|_window, app| {
        view.update(app, |v: &mut AppView, _cx| {
            v.wb.set_selected_cell(1, 1).unwrap();

            v.set_formula_text("=SU");
            let (names, prefix, selected, replace_from) = list_state(v).expect("list shown");
            assert_eq!(prefix, "SU", "typed prefix is highlighted");
            assert_eq!(replace_from, 1, "replacement starts after the =");
            assert_eq!(selected, 0, "first row highlighted by default");
            assert!(names.contains(&"SUM".to_string()));
            assert!(names.iter().all(|name| name.starts_with("SU")));
            assert!(names.len() <= 10, "the list is capped like the webapp");

            v.helper_move_selection(1);
            let (_, _, selected, _) = list_state(v).unwrap();
            assert_eq!(selected, 1, "arrow-down moves the highlight");

            v.helper_move_selection(-5);
            let (_, _, selected, _) = list_state(v).unwrap();
            assert_eq!(selected, 0, "the highlight clamps at the top");

            let text = v.helper_accept().expect("editor still open");
            assert_eq!(
                text,
                format!("={}", names[0]),
                "the first candidate replaces the prefix"
            );
            assert!(text.starts_with('=') && !text.starts_with("=="), "the = survives");
            assert!(
                v.formula_helper_state().is_none(),
                "accepting closes the list"
            );
        });
    });
}

/// Inside a call the helper switches to the signature card, and the active
/// argument follows the cursor's comma count.
#[gpui_kit::test]
fn call_context_shows_the_signature_card(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));

    cx.update(|_window, app| {
        view.update(app, |v: &mut AppView, _cx| {
            // Editing a cell that is not itself referenced keeps the engine
            // from reporting a circular-reference parse error.
            v.wb.set_selected_cell(5, 3).unwrap();

            v.set_formula_text("=SUM(");
            assert_eq!(detail_state(v), Some(("SUM".to_string(), 0, false)));

            v.set_formula_text("=SUM(B1,");
            assert_eq!(
                detail_state(v),
                Some(("SUM".to_string(), 1, false)),
                "second argument is active after the first comma"
            );

            v.set_formula_text("=SUM(B1,B2,");
            assert_eq!(
                detail_state(v),
                Some(("SUM".to_string(), 2, false)),
                "third argument is active after the second comma"
            );

            // Mid-typing a name inside the call flips back to the list, which
            // is what the engine's trailing-name hint does upstream too.
            v.set_formula_text("=SUM(B1,SU");
            let (names, prefix, _, _) = list_state(v).expect("name list mid-call");
            assert_eq!(prefix, "SU");
            assert!(names.contains(&"SUM".to_string()));

            // Closing the parenthesis leaves the call.
            v.set_formula_text("=SUM(B1,B2)");
            assert!(detail_state(v).is_none(), "card hides outside the call");
        });
    });
}

/// The card remembers its collapsed state across formulas (the webapp keeps
/// it in a module-level `lastCollapsed`).
#[gpui_kit::test]
fn collapsed_state_survives_between_formulas(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));

    cx.update(|_window, app| {
        view.update(app, |v: &mut AppView, _cx| {
            v.wb.set_selected_cell(1, 1).unwrap();

            v.set_formula_text("=IF(");
            assert_eq!(detail_state(v).map(|(_, _, collapsed)| collapsed), Some(false));

            v.helper_toggle_collapsed();
            assert_eq!(detail_state(v).map(|(_, _, collapsed)| collapsed), Some(true));

            v.set_formula_text("=SUM(");
            assert_eq!(
                detail_state(v).map(|(_, _, collapsed)| collapsed),
                Some(true),
                "the next card opens collapsed too"
            );
        });
    });
}

/// Everything the card draws comes from the catalogue, and extra commas clamp
/// onto the repeating argument instead of blanking the signature.
#[test]
fn card_content_comes_from_the_catalogue() {
    let sum = formula_helper::lookup("sum").expect("SUM is catalogued");
    let args = formula_helper::signature_args(sum, 0);
    assert_eq!(args[0].label, "number1");
    assert!(args[0].active);
    assert_eq!(
        args.iter().filter(|arg| arg.active).count(),
        1,
        "exactly one argument is highlighted"
    );

    let clamped = formula_helper::signature_args(sum, 9);
    assert_eq!(clamped.iter().filter(|arg| arg.active).count(), 1);
    assert_eq!(clamped.last().map(|arg| arg.active), Some(true));

    assert!(!sum.description.is_empty());
    assert!(!sum.examples.is_empty());
    assert_eq!(
        formula_helper::first_sentence(sum.description),
        "Adds all numbers in a range together and returns the total."
    );
    assert!(formula_helper::docs_url(sum.name, sum.category)
        .expect("SUM has a docs page")
        .starts_with("https://docs.ironcalc.com/functions/math_and_trigonometry/sum.html"));
}
