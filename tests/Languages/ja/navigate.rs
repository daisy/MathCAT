//! What the Japanese navigation commands announce.
//!
//! These cover the command prefix only (the part say-command produces); the
//! description that follows it comes from NavigationParts and is asserted
//! elsewhere, so those checks compare everything up to the first pause.
//! The announcements that are not a command prefix -- moving into a notation,
//! undo, the placemarkers -- are compared whole.

use crate::common::*;
use anyhow::Result;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn init_nav(mathml: &str) -> Result<()> {
    init_nav_in_mode(mathml, "Enhanced")
}

fn init_nav_in_mode(mathml: &str, nav_mode: &str) -> Result<()> {
    set_rules_dir(abs_rules_dir_path())?;
    set_preference("Language", "ja")?;
    set_preference("SpeechStyle", "SimpleSpeak")?;
    set_preference("Verbosity", "Medium")?;
    set_preference("NavMode", nav_mode)?;
    set_preference("NavVerbosity", "Verbose")?;
    set_preference("AutoZoomOut", "False")?;
    set_preference("Overview", "False")?;
    set_mathml(mathml)?;
    Ok(())
}

fn assert_command_prefix(mathml: &str, commands: &[&str], expected: &str) -> Result<()> {
    assert_command_prefix_in_mode(mathml, "Enhanced", commands, expected)
}

fn assert_command_prefix_in_mode(mathml: &str, nav_mode: &str, commands: &[&str], expected: &str) -> Result<()> {
    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        init_nav_in_mode(mathml, nav_mode)?;
        let mut speech = String::new();
        for command in commands {
            speech = do_navigate_command(command)?;
        }
        let prefix = speech.split(';').next().unwrap_or("").trim().to_string();
        assert_eq!(prefix, expected, "full speech was {speech:?}");
        Ok(())
    }));
    report_any_panic(result)
}

fn assert_speech(mathml: &str, commands: &[&str], expected: &str) -> Result<()> {
    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        init_nav(mathml)?;
        let mut speech = String::new();
        for command in commands {
            speech = do_navigate_command(command)?;
        }
        assert_eq!(speech.trim(), expected);
        Ok(())
    }));
    report_any_panic(result)
}

const EXPR: &str = r#"<math><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>1</mn></mrow></math>"#;

/// A leaf with more than one character, so that zooming in has a first
/// character to land on.
const MULTI_CHAR: &str = r#"<math><mrow><mi>xy</mi><mo>+</mo><mn>1</mn></mrow></math>"#;

const TABLE: &str = r#"<math><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr><mtr><mtd><mn>3</mn></mtd><mtd><mn>4</mn></mtd></mtr></mtable></math>"#;

/// The prefix used to be the English word "zoom", spoken as-is by a Japanese
/// synthesiser. ズーム + イン also reads as the ordinary loanword.
#[test]
fn zoom_prefix_is_japanese() -> Result<()> {
    assert_command_prefix(EXPR, &["ZoomIn"], "ズーム イン")
}

#[test]
fn zoom_out_prefix_is_japanese() -> Result<()> {
    assert_command_prefix(EXPR, &["ZoomIn", "ZoomOut"], "ズーム アウト")
}

/// Japanese puts the target before the verb, with the particle the verb takes:
/// 右 に 移動, not 移動 右.
#[test]
fn move_says_target_before_verb() -> Result<()> {
    assert_command_prefix(EXPR, &["ZoomIn", "MoveNext"], "右 に 移動")
}

/// Read and describe take を, not に, on the same direction word.
#[test]
fn read_takes_its_own_particle() -> Result<()> {
    assert_command_prefix(EXPR, &["ZoomIn", "ReadNext"], "右 を 読み上げ")
}

/// The U+F8FE concatenation joins the suffix onto the prefix with no space,
/// so this has to come out as one word.
#[test]
fn zoom_in_all_is_one_phrase() -> Result<()> {
    assert_command_prefix(EXPR, &["ZoomInAll"], "ズームインを最大にしました")
}

/// ReadCurrent is announced by its own rule, which has to use the same order.
#[test]
fn read_current_says_target_first() -> Result<()> {
    assert_command_prefix(EXPR, &["ZoomIn", "ReadCurrent"], "現在 を読み上げ")
}

/// Moving into or out of a 2D notation spoke the English literal that $Move2D
/// carries -- "in", "out of", "end of", "start of" -- because the rule was
/// copied from en, where that variable is already English. Japanese also wants
/// it after the part it applies to, not in front of it.
#[test]
fn moving_into_a_notation_is_japanese() -> Result<()> {
    assert_speech(EXPR, &["ZoomIn", "ZoomIn"], "ズーム イン; 底 に入る; x")
}

/// The parts of a root are named 根号の中 and こん指数: Open JTalk reads 根 alone
/// as ネ and 根指数 as ネシスー.
#[test]
fn the_parts_of_a_root_are_read_correctly() -> Result<()> {
    let expr = "<math><mroot><mi>x</mi><mn>3</mn></mroot></math>";
    assert_speech(expr, &["ZoomIn"], "ズーム イン; 根号の中 に入る; x")?;
    assert_speech(expr, &["ZoomIn", "MoveNext"], "右 に 移動; こん指数 に入る; 3")
}

/// Undo listed the verb first (元に戻す ズームイン = "undo zoom in"), which is the
/// English order; Japanese names what is undone and then 元に戻す.
#[test]
fn undo_names_what_is_undone_first() -> Result<()> {
    assert_speech(EXPR, &["ZoomIn", "MoveLastLocation"], "ズームイン を 元に戻す; x の 2 乗 プラス 1")
}

/// The placemarker announcements had the same shape: 読み上げ プレースホルダー 3
/// is "read placeholder 3" word for word. The particle each verb takes is the
/// one the move commands already use.
#[test]
fn placemarker_names_the_placeholder_first() -> Result<()> {
    assert_speech(EXPR, &["SetPlacemarker3"], "プレースホルダー 3 を 設定; x の 2 乗 プラス 1")
}

#[test]
fn reading_a_placemarker_names_it_first() -> Result<()> {
    assert_speech(EXPR, &["SetPlacemarker3", "Read3"], "プレースホルダー 3 を 読み上げ; x の 2 乗 プラス 1")
}

/// Character mode steps inside a leaf: ZoomInAll reaches the leaf, and one more
/// ZoomIn lands on its first character (the same sequence as move_inside_leaves
/// in src/navigate.rs). The other two zoom reports are sentences
/// (ズームインを最大にしました, 文字までズームしました); this one was a bare noun
/// phrase, so it did not read as a report of where the zoom ended up.
#[test]
fn zooming_to_the_first_character_reports_it() -> Result<()> {
    assert_command_prefix_in_mode(
        MULTI_CHAR, "Character", &["ZoomInAll", "ZoomIn"], "最初の文字までズームしました")
}

/// The three navigation modes are spoken as <word> + モード. 文字 and 拡張 are
/// ordinary words; シンプル was a transliteration sitting between them.
#[test]
fn the_simple_mode_is_named_like_the_others() -> Result<()> {
    assert_command_prefix(EXPR, &["ToggleZoomLockUp", "ToggleZoomLockUp"], "簡易 モード")
}

/// エントリ appeared exactly once in the whole Japanese rule set. This rule
/// speaks ぎょう and 列 straight after it, and the sibling rule says 表, so セル is
/// the word these rules already use for the thing being read.
#[test]
fn reading_the_current_cell_calls_it_a_cell() -> Result<()> {
    assert_command_prefix(TABLE, &["ZoomInAll", "ReadCellCurrent"], "現在のセルを読む")
}

/// The two states of one toggle. The other is the sentence 移動後に式を読み上げる;
/// this one was the noun phrase 移動後の式の概要, which does not say what will
/// happen to it.
#[test]
fn the_overview_toggle_says_what_it_will_do() -> Result<()> {
    assert_command_prefix(EXPR, &["ToggleSpeakMode"], "移動後に式の概要を読み上げる")
}

/// Moving up or down a table names the row, and that word is ぎょう: written 行,
/// Open JTalk read it クダリ or アルキ (前の行はありません was マエノクダリワアリマセン).
#[test]
fn moving_between_rows_names_the_row_in_kana() -> Result<()> {
    assert_speech(TABLE, &["ZoomInAll", "MoveCellDown", "MoveCellUp"], "上に移動; ぎょう 1, 列 1; 1")?;
    // NEEDS HUMAN VERIFICATION: Verbose now says 'cannot move up' before the edge (it was only the edge)
    assert_speech(TABLE, &["ZoomInAll", "MoveCellUp"], "上に移動できません; 前のぎょうはありません")
}

/// In a system of equations, each row is one equation and it is parsed as one (the cells are pieces of the equation):
/// zooming in goes through the structure of the equation (e.g., its left side "x minus 3 y"), the edges say which equation
/// it is, and zooming out goes back to the equation.
#[test]
fn system_of_equations_row() -> Result<()> {
    let expr = r#"<math><mtable columnalign="right left right center right">
      <mtr><mtd><mi>x</mi></mtd><mtd><mo>&#x2212;</mo></mtd><mtd><mn>3</mn><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><mn>5</mn></mtd></mtr>
      <mtr><mtd><mn>2</mn><mi>x</mi></mtd><mtd><mo>+</mo></mtd><mtd><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><mn>1</mn></mtd></mtr>
    </mtable></math>"#;
    return assert_nav_sequence("ja", expr,
        &["ZoomIn",
          "ZoomIn",
          "ZoomIn",
          "MoveNext",
          "MoveNext",
          "ZoomOut",
          "MoveNext",
          "MoveNext",
          "MoveNext",
          "ZoomOut",
          "MoveNext",
          "ZoomIn",
          "ZoomIn",
          "MovePrevious"],
        &["ズーム イン; 式 1; x マイナス 3 y; イコール 5",
          "ズーム イン; x マイナス 3 y",
          "ズーム イン; x",
          "右 に 移動; マイナス",
          "右 に 移動; 3 y",
          "ズーム アウト; x マイナス 3 y",
          "右 に 移動; イコール",
          "右 に 移動; 5",
          "右に移動できません; 式 1 の終わり",
          "ズーム アウト; 式 1; x マイナス 3 y; イコール 5",
          "右 に 移動; 式 2; 2 x プラス y, イコール 1",
          "ズーム イン; 2 x プラス y",
          "ズーム イン; 2 x",
          "左に移動できません; 式 2 の始め"]);
}

/// In a system of equations, there are no columns to move along in an equation: moving up or down a cell goes to the
/// equation above or below, moving left or right a cell can't be done, and reading the current cell says which equation it is.
/// Moving to the start or end of the line stays in the equation.
#[test]
fn system_of_equations_cells() -> Result<()> {
    let expr = r#"<math><mtable columnalign="right left right center right">
      <mtr><mtd><mi>x</mi></mtd><mtd><mo>&#x2212;</mo></mtd><mtd><mn>3</mn><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><mn>5</mn></mtd></mtr>
      <mtr><mtd><mn>2</mn><mi>x</mi></mtd><mtd><mo>+</mo></mtd><mtd><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><mn>1</mn></mtd></mtr>
    </mtable></math>"#;
    return assert_nav_sequence("ja", expr,
        &["ZoomIn",
          "ZoomIn",
          "ZoomIn",
          "MoveCellNext",
          "ReadCellCurrent",
          "MoveLineEnd",
          "MoveLineStart",
          "MoveCellDown",
          "MoveCellDown",
          "MoveCellUp",
          "MoveStart",
          "MoveEnd"],
        &["ズーム イン; 式 1; x マイナス 3 y; イコール 5",
          "ズーム イン; x マイナス 3 y",
          "ズーム イン; x",
          "右に移動できません; 次の列はありません",
          "現在のセルを読む; 式 1, x",
          "ぎょうの末尾に移動; 5",
          "ぎょうの先頭に移動; x マイナス 3 y",
          "下に移動; 式 2; 2 x プラス y, イコール 1",
          "下に移動できません; 次のぎょうはありません",
          "上に移動; 式 1; x マイナス 3 y; イコール 5",
          "数式の先頭に移動; x マイナス 3 y",
          "数式の末尾に移動; 1"]);
}
