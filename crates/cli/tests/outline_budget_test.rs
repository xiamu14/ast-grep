mod common;

use anyhow::Result;
use assert_cmd::{Command, cargo_bin};
use common::create_test_files;
use predicates::str::contains;

#[test]
fn test_outline_direct_below_prints_small_file_directly() -> Result<()> {
  let dir = create_test_files([(
    "small.ts",
    "export function add(a: number, b: number) {\n  return a + b;\n}\n",
  )])?;
  Command::new(cargo_bin!("ast-grep"))
    .current_dir(dir.path())
    .args(["outline", "small.ts", "--direct-below", "10"])
    .assert()
    .success()
    .stdout(contains("small.ts\n1: export function add(a: number, b: number) {\n2:   return a + b;\n3: }\n"));
  Ok(())
}

#[test]
fn test_outline_direct_below_outlines_large_file() -> Result<()> {
  let dir = create_test_files([(
    "large.ts",
    "export function greet(name: string) {\n  const a = 1;\n  const b = 2;\n  const c = 3;\n  const d = 4;\n  return `${name}-${a + b + c + d}`;\n}\n",
  )])?;
  let output = Command::new(cargo_bin!("ast-grep"))
    .current_dir(dir.path())
    .args(["outline", "large.ts", "--direct-below", "3"])
    .output()?;
  assert!(output.status.success());
  let stdout = String::from_utf8(output.stdout)?;
  assert!(stdout.contains("export function greet"));
  assert!(!stdout.contains("const a = 1;"));
  Ok(())
}

#[test]
fn test_outline_max_lines_caps_output() -> Result<()> {
  let dir = create_test_files([(
    "many.ts",
    "export class Service {\n  a() {}\n  b() {}\n  c() {}\n  d() {}\n}\nexport function helperOne() {}\nexport function helperTwo() {}\n",
  )])?;
  let output = Command::new(cargo_bin!("ast-grep"))
    .current_dir(dir.path())
    .args([
      "outline",
      "many.ts",
      "--view",
      "expanded",
      "--max-lines",
      "3",
    ])
    .output()?;
  assert!(output.status.success());
  let stdout = String::from_utf8(output.stdout)?;
  assert!(stdout.lines().count() <= 3, "stdout was:\n{stdout}");
  Ok(())
}
