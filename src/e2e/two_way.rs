//! TESTING.md 3 章: 2-way の差分移動とコピー。

use i_slint_backend_testing::{ElementHandle, ElementQuery};
use slint::ComponentHandle;
use slint::platform::{Key, WindowEvent};

use super::harness::{App, Pane};

// 差分 3 件（行 0, 2, 4）
const LEFT: &str = "a1\ns1\na2\ns2\na3\n";
const RIGHT: &str = "b1\ns1\nb2\ns2\nb3\n";

fn open(name: &str) -> App {
    App::launch(
        name,
        &[("l.txt", LEFT), ("r.txt", RIGHT)],
        &["l.txt", "r.txt"],
    )
}

fn current(app: &App) -> i32 {
    app.window.get_current_diff_index()
}

fn save_left(app: &App) {
    app.press(&[Key::Control], 's');
}

fn save_right(app: &App) {
    app.press(&[Key::Control, Key::Shift], 'S');
}

#[test]
fn merge_menu_moves_between_differences() {
    // What: Merge メニューの先頭・前・次・末尾で現在の差分が移り、両端では反対側へ回る。
    let app = open("menu-nav");
    assert_eq!(current(&app), 0);
    app.window.invoke_next_diff();
    assert_eq!(current(&app), 1);
    app.window.invoke_last_diff();
    assert_eq!(current(&app), 2);
    app.window.invoke_next_diff();
    assert_eq!(current(&app), 0);
    app.window.invoke_prev_diff();
    assert_eq!(current(&app), 2);
    app.window.invoke_first_diff();
    assert_eq!(current(&app), 0);
    assert!(app.status().starts_with("Difference 1 of 3"));
}

#[test]
fn keys_move_between_differences() {
    // What: Alt+↓ / ↑ / Home / End と F8 / F7 で差分を移る。行にカーソルがあっても効く。
    let app = open("key-nav");
    app.click_line(Pane::Left, "s1");
    let alt: &[Key] = &[Key::Alt];
    for (modifiers, key, expected) in [
        (alt, Key::DownArrow, 1),
        (alt, Key::End, 2),
        (alt, Key::UpArrow, 1),
        (alt, Key::Home, 0),
        (&[], Key::F8, 1),
        (&[], Key::F7, 0),
    ] {
        app.press(modifiers, key);
        assert_eq!(current(&app), expected);
        assert!(
            app.status()
                .starts_with(&format!("Difference {} of 3", expected + 1))
        );
    }
}

#[test]
fn toolbar_buttons_move_between_differences() {
    // What: ツールバーの先頭・前・次・末尾ボタンで差分を移る。
    let app = open("toolbar-nav");
    for (id, expected) in [
        ("MainWindow::tb-next", 1),
        ("MainWindow::tb-last", 2),
        ("MainWindow::tb-prev", 1),
        ("MainWindow::tb-first", 0),
    ] {
        app.click_id(id);
        assert_eq!(current(&app), expected, "{id}");
    }
}

#[test]
fn merge_menu_copies_current_difference_both_ways() {
    // What: Merge メニューのコピーは現在の差分だけを写し、保存すると写した内容が書かれる。
    let app = open("menu-copy");
    app.window.invoke_next_diff();
    app.window.invoke_copy_to_right(current(&app));
    assert_eq!(app.tab(|t| t.diff_positions.len()), 2);
    save_right(&app);
    assert_eq!(app.file("r.txt"), "b1\ns1\na2\ns2\nb3\n");
    assert_eq!(app.file("l.txt"), LEFT);

    app.window.invoke_next_diff();
    app.window.invoke_copy_to_left(current(&app));
    save_left(&app);
    assert_eq!(app.file("l.txt"), "a1\ns1\na2\ns2\nb3\n");
    assert_eq!(app.tab(|t| t.diff_positions.len()), 1);
}

#[test]
fn alt_shift_arrows_copy_current_difference() {
    // What: Alt+Shift+→ / ← で現在の差分を右・左へ写す。
    let app = open("alt-shift-copy");
    app.press(&[Key::Alt, Key::Shift], Key::RightArrow);
    save_right(&app);
    assert_eq!(app.file("r.txt"), "a1\ns1\nb2\ns2\nb3\n");

    app.window.invoke_next_diff();
    app.press(&[Key::Alt, Key::Shift], Key::LeftArrow);
    save_left(&app);
    assert_eq!(app.file("l.txt"), "a1\ns1\nb2\ns2\na3\n");
}

#[test]
fn toolbar_copy_buttons_copy_current_difference() {
    // What: ツールバーの左→右、右→左ボタンは現在の差分を写し、画面の行にも反映される。
    let app = open("toolbar-copy");
    app.click_id("MainWindow::tb-copy-r");
    assert_eq!(
        app.rows(Pane::Right)[0].accessible_value().as_deref(),
        Some("a1")
    );
    app.click_id("MainWindow::tb-next");
    app.click_id("MainWindow::tb-copy-l");
    assert_eq!(app.text(Pane::Left), "a1\ns1\nb2\ns2\na3\n");
    assert_eq!(app.text(Pane::Right), "a1\ns1\nb2\ns2\nb3\n");
}

#[test]
fn merging_leaves_no_current_difference_until_navigating() {
    // What: コピーの直後はどの差分も現在にせず、「次へ」「前へ」はマージした場所の前後へ移る。
    let app = open("merge-stays");
    let position = |app: &App| app.tab(|t| t.diff_positions[current(app) as usize]);

    app.window.invoke_next_diff();
    app.window.invoke_copy_to_right(current(&app));
    assert_eq!(current(&app), -1);
    app.window.invoke_next_diff();
    assert_eq!(position(&app), 4);

    app.window.invoke_copy_to_right(current(&app));
    assert_eq!(current(&app), -1);
    app.window.invoke_prev_diff();
    assert_eq!(position(&app), 0);

    app.window.invoke_copy_to_right(current(&app));
    assert_eq!(app.window.get_diff_count(), 0);
}

#[test]
fn next_after_merging_the_last_difference_wraps_to_the_first() {
    // What: 最後の差分をマージした後の「次へ」は先頭の差分へ戻る。
    let app = open("merge-last");
    app.window.invoke_last_diff();
    app.window.invoke_copy_to_right(current(&app));
    app.window.invoke_next_diff();
    assert_eq!(current(&app), 0);
}

#[test]
fn toolbar_copy_and_next_advances_to_next_difference() {
    // What: 「コピー＆次へ」は現在の差分を写して、次の差分を現在にする。
    let app = open("copy-next");
    app.click_id("MainWindow::tb-copy-r-next");
    assert_eq!(app.text(Pane::Right), "a1\ns1\nb2\ns2\nb3\n");
    assert_eq!(app.tab(|t| t.diff_positions[current(&app) as usize]), 2);

    app.click_id("MainWindow::tb-copy-l-next");
    assert_eq!(app.text(Pane::Left), "a1\ns1\nb2\ns2\na3\n");
    assert_eq!(app.tab(|t| t.diff_positions[current(&app) as usize]), 4);
}

#[test]
fn toolbar_copy_all_leaves_no_difference() {
    // What: 全差分コピーは左右どちら向きでも差分を 0 件にし、保存するとコピー先が一致する。
    let app = open("copy-all");
    app.click_id("MainWindow::tb-all-r");
    assert_eq!(app.window.get_diff_count(), 0);
    save_right(&app);
    assert_eq!(app.file("r.txt"), LEFT);

    app.press(&[Key::Control], 'z');
    app.click_id("MainWindow::tb-all-l");
    assert_eq!(app.window.get_diff_count(), 0);
    save_left(&app);
    assert_eq!(app.file("l.txt"), RIGHT);
}

#[test]
fn copy_selection_copies_only_selected_lines() {
    // What: 行番号のクリックと Shift+クリックで選んだ範囲だけが、Copy Selection で写る。
    let app = open("copy-selection");
    // 左ペインの行番号。右ペインより前に並ぶ
    let mut numbers: Vec<_> = ElementQuery::from_root(&app.window)
        .match_id("DiffLineRow::line-no-touch")
        .find_all();
    numbers.sort_by(|a, b| {
        let (a, b) = (a.absolute_position(), b.absolute_position());
        a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y))
    });
    app.click(&numbers[0]);
    let shift = |text| app.window.window().dispatch_event(text);
    shift(WindowEvent::KeyPressed {
        text: Key::Shift.into(),
    });
    app.click(&numbers[2]);
    shift(WindowEvent::KeyReleased {
        text: Key::Shift.into(),
    });

    app.window.invoke_copy_selection_right();
    assert_eq!(app.text(Pane::Right), "a1\ns1\na2\ns2\nb3\n");
    assert_eq!(app.status(), "Copied 2 lines to right");
}

#[test]
fn saving_one_side_keeps_the_other_side_unsaved() {
    // What: 両側が未保存のとき、左を保存した後でも右を保存できる。
    let app = open("save-both");
    app.click_line(Pane::Left, "s1");
    app.cursor_to_end();
    app.type_text("L");
    app.click_line(Pane::Right, "s2");
    app.cursor_to_end();
    app.type_text("R");
    save_left(&app);
    assert!(app.window.get_has_unsaved_changes());
    save_right(&app);
    assert_eq!(app.file("r.txt"), "b1\ns1\nb2\ns2R\nb3\n");
}

/// 折り返し表示に切り替えてから起動した状態にする。
fn open_wrapped(name: &str, left: &str, right: &str) -> App {
    let app = App::launch(
        name,
        &[("l.txt", left), ("r.txt", right)],
        &["l.txt", "r.txt"],
    );
    app.window.set_opt_word_wrap(true);
    app.window.invoke_toggle_word_wrap();
    lay_out(&app);
    app
}

/// 描画の無いテストでは、要素を問い合わせたときにリストの配置が進む。
pub(super) fn lay_out(app: &App) {
    for _ in 0..30 {
        app.settle();
        app.rows(Pane::Left);
    }
}

/// 本文が `text` の行が画面の中に見えているか。
fn on_screen(app: &App, text: &str) -> bool {
    let height = app.window.window().size().to_logical(1.0).height;
    app.rows(Pane::Left).iter().any(|row| {
        let y = row.absolute_position().y;
        row.accessible_value().as_deref() == Some(text) && y > 0.0 && y < height - 20.0
    })
}

// テスト用の描画は折り返しを計算しない（text_size が常に 1 行分の高さを返す）ので、
// 高さがまちまちなときの表示と移動は、実際の画面で確かめること。

#[test]
fn word_wrap_jumps_keep_the_difference_visible() {
    // What: 折り返し表示でも、近い差分と遠い差分への移動で目的の行が画面に入る。
    let diffs = [5, 40, 300, 590];
    let mut left = String::new();
    let mut right = String::new();
    for i in 0..600 {
        let mark = if diffs.contains(&i) { "L" } else { "s" };
        left += &format!("{mark}{i}\n");
        right += &format!("s{i}\n");
    }
    let app = open_wrapped("wrap-jump", &left, &right);
    for (step, expected) in [(1, 1), (1, 2), (1, 3), (-1, 2), (-1, 1), (-1, 0)] {
        if step > 0 {
            app.window.invoke_next_diff();
        } else {
            app.window.invoke_prev_diff();
        }
        lay_out(&app);
        let line = format!("L{}", diffs[expected]);
        assert!(on_screen(&app, &line), "差分 {expected}");
    }
}

#[test]
fn word_wrap_toggle_stays_on_the_current_difference() {
    // What: 折り返しの切り替えを往復しても、現在の差分が画面に残る。
    let mut left = String::new();
    let mut right = String::new();
    for i in 0..600 {
        left += &format!("{}{i}\n", if i == 400 { "L" } else { "s" });
        right += &format!("s{i}\n");
    }
    let app = open_wrapped("wrap-toggle", &left, &right);
    for wrap in [true, false, true] {
        app.window.set_opt_word_wrap(wrap);
        app.window.invoke_toggle_word_wrap();
        lay_out(&app);
        assert!(on_screen(&app, "L400"), "word_wrap={wrap}");
    }
}

#[test]
fn word_wrap_diff_only_shows_a_line_inserted_on_the_right() {
    // What: Diff Only でも、右ペインで Enter して増えた行は隠れない（左はゴースト行）。
    let app = open_wrapped("wrap-diff-only", "a\nx\n", "a\ny\n");
    app.window.set_opt_diff_only(true);
    lay_out(&app);
    app.click_line(Pane::Right, "y");
    app.cursor_to_end();
    app.press(&[], Key::Return);
    lay_out(&app);
    app.type_text("new");
    lay_out(&app);
    assert!(on_screen_right(&app, "new"));
}

/// 右ペインで、本文が `text` の行に高さがあり画面の中にあるか。
fn on_screen_right(app: &App, text: &str) -> bool {
    app.rows(Pane::Right)
        .iter()
        .any(|row| row.accessible_value().as_deref() == Some(text) && row.size().height > 0.0)
}

#[test]
fn word_wrap_edit_saves_without_added_line_breaks() {
    // What: 折り返された行を編集して保存しても、ファイルに改行は増えない。
    let long = "word ".repeat(100);
    let app = open_wrapped("wrap-save", &format!("{long}\nb\n"), "x\nb\n");
    app.click_line(Pane::Left, &long);
    app.type_text("Z");
    save_left(&app);
    let saved = app.file("l.txt");
    assert_eq!(saved.lines().count(), 2);
    assert!(saved.contains('Z'));
}

#[test]
fn word_wrap_setting_survives_restart() {
    // What: 折り返しの設定は再起動しても残る。
    let mut app = open_wrapped("wrap-restart", LEFT, RIGHT);
    app.restart(&["l.txt", "r.txt"]);
    assert!(app.window.get_opt_word_wrap());
}

/// ポインターを要素の中央へ置き、ツールチップの待ち時間を過ぎさせる。
fn hover(app: &App, id: &str) {
    let element = &app.elements(id)[0];
    let (pos, size) = (element.absolute_position(), element.size());
    let position = slint::LogicalPosition::new(pos.x + size.width / 2.0, pos.y + size.height / 2.0);
    app.window
        .window()
        .dispatch_event(slint::platform::WindowEvent::PointerMoved { position });
    lay_out(app);
}

fn tooltips(app: &App) -> usize {
    app.elements("TooltipLayer::bubble-text").len()
}

#[test]
fn hovering_a_toolbar_button_shows_its_tooltip() {
    // What: ツールバーのボタンに乗せると説明が出る。無効なボタンでも出る。
    let app = open("tooltip");
    assert_eq!(tooltips(&app), 0);
    hover(&app, "MainWindow::tb-next");
    assert_eq!(tooltips(&app), 1);
    assert_eq!(app.status(), "Next Difference");
    // 吹き出しはそのボタンのすぐ下に出る
    let button = app.elements("MainWindow::tb-next")[0].absolute_position();
    let bubble = app.elements("TooltipLayer::bubble-text")[0].absolute_position();
    assert!((bubble.x - button.x).abs() < 20.0, "{bubble:?} {button:?}");
    assert!(
        bubble.y > button.y && bubble.y < button.y + 60.0,
        "{bubble:?} {button:?}"
    );

    hover(&app, "MainWindow::tb-save");
    assert_eq!(tooltips(&app), 1);
    assert_eq!(app.status(), "Save...");
}

#[test]
fn tooltips_can_be_turned_off_and_stay_off() {
    // What: View > Tooltips を切ると吹き出しは出ず、再起動後も切れたまま。
    let mut app = open("tooltip-off");
    app.window.set_opt_show_tooltips(false);
    app.window.invoke_toggle_tooltips();
    hover(&app, "MainWindow::tb-next");
    assert_eq!(tooltips(&app), 0);

    app.restart(&["l.txt", "r.txt"]);
    assert!(!app.window.get_opt_show_tooltips());
}

/// 画面の上から順に `index` 番目の、指定した向きの矢印を押す。
fn click_arrow(app: &App, label: &str, index: usize) {
    let mut arrows = arrows(app, label);
    arrows.sort_by(|a, b| a.absolute_position().y.total_cmp(&b.absolute_position().y));
    app.click(&arrows[index]);
}

fn arrows(app: &App, label: &str) -> Vec<ElementHandle> {
    app.elements("DiffLineRow::merge-arrow")
        .into_iter()
        .filter(|e| e.accessible_label().as_deref() == Some(label))
        .collect()
}

const TO_RIGHT: &str = "Copy block to right";
const TO_LEFT: &str = "Copy block to left";

#[test]
fn merge_arrows_copy_their_own_block_and_stay() {
    // What: ブロックの矢印はそのブロックだけを矢印の向きへ写し、次の差分は現在にしない。
    let app = open("arrows");
    assert_eq!(arrows(&app, TO_RIGHT).len(), 3);
    assert_eq!(arrows(&app, TO_LEFT).len(), 3);

    click_arrow(&app, TO_RIGHT, 1);
    assert_eq!(app.text(Pane::Right), "b1\ns1\na2\ns2\nb3\n");
    assert_eq!(current(&app), -1);

    // 先頭行のブロック
    click_arrow(&app, TO_LEFT, 0);
    assert_eq!(app.text(Pane::Left), "b1\ns1\na2\ns2\na3\n");
    assert_eq!(arrows(&app, TO_RIGHT).len(), 1);
}

/// 右にだけある 2 行のブロックは、右ペインの矢印 1 つで左へ写せる。
fn check_one_side_block(app: &App) {
    lay_out(app);
    assert_eq!(arrows(app, TO_RIGHT).len(), 0);
    assert_eq!(arrows(app, TO_LEFT).len(), 1);
    click_arrow(app, TO_LEFT, 0);
    assert_eq!(app.text(Pane::Left), "s1\nx\ny\ns2\n");
}

#[test]
fn a_block_on_one_side_has_an_arrow_on_that_side_only() {
    // What: 片側だけにある行のブロックは、本文のある側にだけ矢印を 1 つ出す。
    let app = App::launch(
        "arrow-oneside",
        &[("l.txt", "s1\ns2\n"), ("r.txt", "s1\nx\ny\ns2\n")],
        &["l.txt", "r.txt"],
    );
    check_one_side_block(&app);
}

#[test]
fn a_block_on_one_side_has_one_arrow_with_word_wrap() {
    // What: 折り返し表示でも同じ。
    check_one_side_block(&open_wrapped(
        "arrow-oneside-wrap",
        "s1\ns2\n",
        "s1\nx\ny\ns2\n",
    ));
}

#[test]
fn merge_arrows_work_when_only_differences_are_shown() {
    // What: Diff Only でも矢印で写せる。
    let app = open("arrow-diff-only");
    app.window.set_opt_diff_only(true);
    lay_out(&app);
    click_arrow(&app, TO_RIGHT, 2);
    assert_eq!(app.text(Pane::Right), "b1\ns1\nb2\ns2\na3\n");
}

#[test]
fn merge_arrows_work_with_a_status_filter() {
    // What: 状態フィルター中も、表示されている変更ブロックは矢印で写せる。
    let app = open("arrow-filter");
    app.window.set_diff_status_filter(3);
    lay_out(&app);
    click_arrow(&app, TO_RIGHT, 1);
    assert_eq!(app.text(Pane::Right), "b1\ns1\na2\ns2\nb3\n");
}

/// 左ペインの画面の行を、上から順に本文で返す。
fn left_rows(app: &App) -> Vec<String> {
    lay_out(app);
    app.rows(Pane::Left)
        .iter()
        .map(|row| row.accessible_value().unwrap_or_default().to_string())
        .collect()
}

#[test]
fn a_merge_which_removes_rows_updates_the_list_and_can_be_undone() {
    // What: 行数が減るマージと取り消しで、画面の行が本文と一致し続ける (モデルは使い回す)。
    let app = App::launch(
        "arrow-shrink",
        &[("l.txt", "s1\na\nb\nc\ns2\n"), ("r.txt", "s1\nz\ns2\n")],
        &["l.txt", "r.txt"],
    );
    let before = left_rows(&app);
    click_arrow(&app, TO_LEFT, 0);
    assert_eq!(left_rows(&app), ["s1", "z", "s2"]);

    app.window.invoke_undo();
    assert_eq!(left_rows(&app), before);
    assert_eq!(arrows(&app, TO_LEFT).len(), 1);
}

/// 画面の先頭に見えている行の番号。`origin` は一覧の上端の y。
pub(super) fn top_line(app: &App, origin: f32) -> usize {
    lay_out(app);
    app.rows(Pane::Left)
        .iter()
        .find(|row| row.absolute_position().y >= origin)
        .and_then(|row| row.accessible_value())
        .and_then(|text| text[1..].parse().ok())
        .expect("行が画面に無い")
}

#[test]
fn page_keys_scroll_the_text_by_a_screen() {
    // What: PageDown / PageUp で 1 画面ずつ送る。行にカーソルがあっても、続けて押しても効く。
    check_page_keys(false);
}

#[test]
fn word_wrap_page_keys_scroll_the_text_by_a_screen() {
    // What: 折り返し表示でも PageDown / PageUp が効く。
    check_page_keys(true);
}

// 開いたときは現在の差分が表示されるので、差分は先頭の行に置く。
fn check_page_keys(wrap: bool) {
    let mut left = String::new();
    let mut right = String::new();
    for i in 0..600 {
        left += &format!("s{i}\n");
        right += &format!("{}{i}\n", if i == 0 { "R" } else { "s" });
    }
    let app = App::launch(
        &format!("page-keys-{wrap}"),
        &[("l.txt", &left), ("r.txt", &right)],
        &["l.txt", "r.txt"],
    );
    if wrap {
        app.window.set_opt_word_wrap(true);
        app.window.invoke_toggle_word_wrap();
    }
    lay_out(&app);
    let origin = app.rows(Pane::Left)[0].absolute_position().y - 1.0;
    app.click_line(Pane::Left, "s1");

    app.press(&[], Key::PageDown);
    let first = top_line(&app, origin);
    app.press(&[], Key::PageDown);
    let second = top_line(&app, origin);
    assert!(first > 5, "word_wrap={wrap}: {first}");
    assert!(second > first + 5, "word_wrap={wrap}: {first} {second}");

    app.press(&[], Key::PageUp);
    app.press(&[], Key::PageUp);
    app.press(&[], Key::PageUp);
    assert_eq!(top_line(&app, origin), 0, "word_wrap={wrap}");
}
