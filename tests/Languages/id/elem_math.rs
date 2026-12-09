//! Elementary math (mstack and mlongdiv) speech and navigation in Indonesian.
//!
//! The expected speech comes from the translations in id/definitions.yaml and id/SharedRules/elem-math.yaml,
//! most of which are marked as needing to be checked (!t and t:). When they are checked, these tests need to be too.

use crate::common::*;
use anyhow::Result;

const ADDITION: &str = "<math><mstack><mn>424</mn><msrow><mo>+</mo><none/><mn>33</mn></msrow><msline/><mn>457</mn></mstack></math>";
const SUBTRACTION: &str = r#"<math><mstack>
    <mscarries crossout='updiagonalstrike'><mn>2</mn><mn>12</mn><mscarry crossout='none'><none/></mscarry></mscarries>
    <mn>2,327</mn>
    <msrow><mo>-</mo><mn>1,156</mn></msrow>
    <msline/>
    <mn>1,171</mn>
  </mstack></math>"#;
const LONG_DIVISION: &str = "<math><mlongdiv longdivstyle='lefttop'><mn>3</mn><mn>435</mn><mn>1305</mn>
    <msgroup position='2' shift='-1'><msgroup><mn>12</mn><msline length='2'/></msgroup>
    <msgroup><mn>10</mn><mn>9</mn><msline length='2'/></msgroup><msgroup><mn>15</mn><mn>15</mn><msline length='2'/><mn>0</mn></msgroup>
    </msgroup></mlongdiv></math>";

/// An addition problem: the operator is said before the row it is in, and the line is said as 'equals'.
#[test]
fn addition() -> Result<()> {
    test("id", "ClearSpeak", ADDITION,
         // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
         "soal penjumlahan bersusun; 424, tambah, 33, sama dengan; 457; akhir soal")?;
    return Ok(());
}

/// A subtraction problem with crossed out digits and carries (borrows) above it. Each carry is said with its column.
#[test]
fn subtraction_with_borrows() -> Result<()> {
    test("id", "ClearSpeak", SUBTRACTION,
         // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
         "soal pengurangan bersusun; coretan dan simpanan 2 di kolom ratusan, coretan dan simpanan 12 di kolom puluhan; 2327, kurang, 1156, sama dengan; 1171; akhir soal")?;
    return Ok(());
}

/// A crossout with no carry in its column, and a carry that is underlined.
#[test]
fn subtraction_crossout_without_carry() -> Result<()> {
    test("id", "ClearSpeak", r#"<math><mstack><mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries><mn>52</mn><msrow><mo>-</mo><mn>7</mn></msrow><msline/><mn>45</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
         "soal pengurangan bersusun; coretan di kolom puluhan, simpanan 10 di kolom satuan, 52, kurang, 7, sama dengan; 45; akhir soal")?;
    return Ok(());
}

/// A line over the last digit of a number marks a repeating decimal.
#[test]
fn repeating_decimal() -> Result<()> {
    test("id", "ClearSpeak", r#"<math><mstack decimalcharacter=',' stackalign='right'><msline length='1'/><mn>0,3333</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
         "desimal berulang, 0 koma 3 3 3, diikuti oleh angka berulang, 3")?;
    return Ok(());
}

/// A long division with no steps is said as a division.
#[test]
fn simple_long_division() -> Result<()> {
    test("id", "ClearSpeak", r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
         "soal pembagian bersusun 1306 dibagi 3 sama dengan 435, akhir pembagian bersusun")?;
    return Ok(());
}

/// The steps of a long division are explained when the whole long division is read.
#[test]
fn long_division_steps() -> Result<()> {
    test("id", "ClearSpeak", LONG_DIVISION,
         // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
         "1305, dibagi 3, sama dengan, 435; berikut langkah-langkahnya; 3 kali, 4 di kolom ratusan sama dengan 12 di kolom ratusan; 1305 di kolom satuan, kurang, 12 di kolom ratusan sama dengan 1 di kolom ratusan; langkah berikutnya: 3 kali, 3 di kolom puluhan sama dengan 9 di kolom puluhan; 10 di kolom puluhan, kurang, 9 di kolom puluhan sama dengan 1 di kolom puluhan; langkah berikutnya: 3 kali, 5 di kolom satuan sama dengan 15; 15 di kolom satuan, kurang, 15 di kolom satuan sama dengan 0 di kolom satuan, akhir pembagian bersusun")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by.
#[test]
fn line_shifted_2() -> Result<()> {
    test("id", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='2'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
         "baris-baris bilangan 123, garis bergeser ke kiri 2 angka, 45; akhir bilangan")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by (the word for digit can depend upon the number).
#[test]
fn line_shifted_5() -> Result<()> {
    test("id", "ClearSpeak", "<math><mstack><mn>1234567</mn><msline position='5'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
         "baris-baris bilangan 1234567, garis bergeser ke kiri 5 angka, 45; akhir bilangan")?;
    return Ok(());
}

/// Moving by cells in an addition problem says the row and the column of what is moved to. The line is said as 'equals'.
#[test]
fn navigate_addition() -> Result<()> {
    return assert_nav_sequence("id", ADDITION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellDown", "MoveCellDown", "MoveCellDown", "MoveCellUp"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "perbesar; baris 1, 424",
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "perbesar; 4 di kolom ratusan",
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "pindah ke kanan; 2 di kolom puluhan",
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "pindah ke bawah; baris 2; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "pindah ke bawah; baris 3; sama dengan",
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "pindah ke bawah; baris 4; 5 di kolom puluhan",
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "pindah ke atas; baris 3; sama dengan",
        ]);
}

/// Moving through a row of carries says each carry (or that there isn't one) with its column, and a crossed out digit is said as crossed out.
#[test]
fn navigate_borrows() -> Result<()> {
    return assert_nav_sequence("id", SUBTRACTION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellNext", "MoveCellDown", "MoveCellPrevious"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "perbesar; baris 1, coretan dan simpanan 2 di kolom ratusan, coretan dan simpanan 12 di kolom puluhan",
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "perbesar; coretan dan simpanan 2 di kolom ratusan",
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "pindah ke kanan; coretan dan simpanan 12 di kolom puluhan",
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "pindah ke kanan; tidak ada coretan atau simpanan di kolom satuan",
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "pindah ke bawah; baris 2; kolom satuan; 7",
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "pindah ke kiri; 2 dicoret di kolom puluhan",
        ]);
}

/// Moving in a long division follows how it is drawn (here, the US style). The divisor, the dividend, and the result are named.
#[test]
fn navigate_long_division() -> Result<()> {
    return assert_nav_sequence("id", LONG_DIVISION,
        &["ZoomIn", "MoveNext", "MoveNext", "MoveCellPrevious", "MoveCellNext", "MoveCellUp", "MoveCellDown", "MoveCellDown"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "perbesar; hasil bagi, 435",
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "pindah ke kanan; pembagi; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "pindah ke kanan; yang dibagi; 1305",
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "pindah ke kiri; pembagi; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "pindah ke kanan; yang dibagi; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "pindah ke atas; hasil bagi; kosong di kolom ribuan",
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "pindah ke bawah; yang dibagi; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Indonesian speaker
            "pindah ke bawah; baris 2; 1",
        ]);
}
