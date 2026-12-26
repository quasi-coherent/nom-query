use nom::error::Error;
use nom_query::Statement;
use nom_query::dialect::{Defaults, Dialect, MySql, Postgres, Sqlite};

fn split<'a, D>(dialect: D, sql: &'a str) -> Vec<&'a str>
where
    D: Dialect<'a, Error = Error<&'a str>>,
{
    Statement::new(dialect).iter_statements(sql).map(Result::unwrap).collect()
}

#[test]
fn splits_on_semicolon() {
    let sql = "SELECT 1;\nSELECT 2";
    assert_eq!(split(Postgres, sql), ["SELECT 1;", "SELECT 2"]);
}

#[test]
fn skips_trailing_whitespace() {
    assert_eq!(split(Sqlite, "SELECT 1;\n\n  \n"), ["SELECT 1;"]);
}

#[test]
fn common_quotes_and_comments() {
    let sql = "SELECT 'a;b', \"c;d\" -- e;f\n/* g;h */;\nSELECT 2;";
    assert_eq!(
        split(Sqlite, sql),
        ["SELECT 'a;b', \"c;d\" -- e;f\n/* g;h */;", "SELECT 2;"]
    );
}

#[test]
fn postgres_nested_block_comment() {
    let sql = "/* a /* b; */ c; */ SELECT 1;\nSELECT 2;";
    assert_eq!(
        split(Postgres, sql),
        ["/* a /* b; */ c; */ SELECT 1;", "SELECT 2;"]
    );
}

#[test]
fn postgres_dollar_quoted() {
    let sql = "SELECT $fn$ a; $x$ b; $fn$;\nSELECT $$;$$;";
    assert_eq!(
        split(Postgres, sql),
        ["SELECT $fn$ a; $x$ b; $fn$;", "SELECT $$;$$;"]
    );
}

#[test]
fn postgres_function() {
    let sql = "CREATE FUNCTION add(a integer, b integer) RETURNS integer AS $$\n\tBEGIN\n\t\tRETURN a + b;\n\tEND;\n$$ LANGUAGE plpgsql;\nSELECT add(1, 2);";
    assert_eq!(
        split(Postgres, sql),
        [
            "CREATE FUNCTION add(a integer, b integer) RETURNS integer AS $$\n\tBEGIN\n\t\tRETURN a + b;\n\tEND;\n$$ LANGUAGE plpgsql;",
            "SELECT add(1, 2);"
        ],
    )
}

#[test]
fn postgres_transaction() {
    let sql = "BEGIN;\n\tDELETE FROM t WHERE x ='a;b';\nROLLBACK;\nSELECT x\nFROM t\nWHERE x = 'a;b';";
    assert_eq!(
        split(Postgres, sql),
        [
            "BEGIN;\n\tDELETE FROM t WHERE x ='a;b';\nROLLBACK;",
            "SELECT x\nFROM t\nWHERE x = 'a;b';",
        ]
    )
}

#[test]
fn postgres_transaction_case() {
    let sql = "BEGIN;\nUPDATE t SET x = CASE WHEN y THEN 1 ELSE 2 END;\nCOMMIT;\nSELECT 2;";
    assert_eq!(
        split(Postgres, sql),
        [
            "BEGIN;\nUPDATE t SET x = CASE WHEN y THEN 1 ELSE 2 END;\nCOMMIT;",
            "SELECT 2;",
        ]
    )
}

#[test]
fn postgres_positional_parameters() {
    let sql = "SELECT $1, $2;\nSELECT 2;";
    assert_eq!(split(Postgres, sql), ["SELECT $1, $2;", "SELECT 2;"]);
}

#[test]
fn postgres_backslash_does_not_escape() {
    let sql = "SELECT 'a\\';\nSELECT 'b';";
    assert_eq!(split(Postgres, sql), ["SELECT 'a\\';", "SELECT 'b';"]);
}

#[test]
fn mysql_escaped_quotes() {
    let sql = "SELECT 'a\\';b', \"c\\\";d\";\nSELECT 2;";
    assert_eq!(
        split(MySql, sql),
        ["SELECT 'a\\';b', \"c\\\";d\";", "SELECT 2;"]
    );
}

#[test]
fn mysql_hash_comment() {
    let sql = "SELECT 1 # a;b\n;\nSELECT 2;";
    assert_eq!(split(MySql, sql), ["SELECT 1 # a;b\n;", "SELECT 2;"]);
}

#[test]
fn sqlite_backtick_identifier() {
    let sql = "SELECT `a;b` FROM t;\nSELECT 2;";
    assert_eq!(split(Sqlite, sql), ["SELECT `a;b` FROM t;", "SELECT 2;"]);
}

#[test]
fn default_dialect() {
    let sql = "SELECT 1;\nSELECT 'a;b' AS c;\n-- comment with ; in it\nSELECT 1\nWHERE x = 'a;b;c;'\n;";
    assert_eq!(
        split(Defaults, sql),
        [
            "SELECT 1;",
            "SELECT 'a;b' AS c;",
            "-- comment with ; in it\nSELECT 1\nWHERE x = 'a;b;c;'\n;"
        ]
    )
}

#[test]
fn mysql_trigger_end_if() {
    let sql = "CREATE TRIGGER trg AFTER INSERT ON t\nFOR EACH ROW\nBEGIN\n  IF NEW.x IS NOT NULL THEN\n    INSERT INTO u VALUES (NEW.x);\n  END IF;\nEND;\nSELECT 2;";
    assert_eq!(
        split(MySql, sql),
        [
            "CREATE TRIGGER trg AFTER INSERT ON t\nFOR EACH ROW\nBEGIN\n  IF NEW.x IS NOT NULL THEN\n    INSERT INTO u VALUES (NEW.x);\n  END IF;\nEND;",
            "SELECT 2;",
        ]
    );
}

#[test]
fn mysql_end_loops() {
    for kw in ["LOOP", "WHILE", "REPEAT", "loop", "\n\tLOOP"] {
        let block = format!(
            "CREATE PROCEDURE p()\nBEGIN\n  l: {kw} SELECT 1; END {kw} l;\n  SELECT 2;\nEND;"
        );
        let sql = format!("{block}\nSELECT 3;");
        assert_eq!(split(MySql, &sql), [block.as_str(), "SELECT 3;"]);
    }
}

#[test]
fn mysql_end_case() {
    let block = "CREATE PROCEDURE p(x INT)\nBEGIN\n  CASE x\n    WHEN 1 THEN\n      IF x THEN SELECT 1; END IF;\n    ELSE SELECT CASE x WHEN 2 THEN 'a' END;\n  END CASE;\n  SELECT 2;\nEND;";
    let sql = format!("{block}\nSELECT 3;");
    assert_eq!(split(MySql, &sql), [block, "SELECT 3;"]);
}

#[test]
fn mysql_nested_blocks() {
    let block = "CREATE PROCEDURE p()\nBEGIN\n  BEGIN\n    IF 1 THEN SELECT 1; END IF;\n  END;\n  SELECT 2;\nEND;";
    let sql = format!("{block}\nSELECT 3;");
    assert_eq!(split(MySql, &sql), [block, "SELECT 3;"]);
}

#[test]
fn end_label_is_not_a_compound_end() {
    // The label only starts with a keyword.
    let block = "CREATE PROCEDURE p()\nloop_a: BEGIN\n  SELECT 1;\nEND loop_a;";
    let sql = format!("{block}\nSELECT 2;");
    assert_eq!(split(MySql, &sql), [block, "SELECT 2;"]);
}

#[test]
fn mysql_end_case_only() {
    let block = "CREATE PROCEDURE p(x INT)\nBEGIN\n  CASE x WHEN 1 THEN SELECT 1; END CASE;\n  SELECT 2;\nEND;";
    let sql = format!("{block}\nSELECT 3;");
    assert_eq!(split(MySql, &sql), [block, "SELECT 3;"]);
}

#[test]
fn mysql_procedure_transaction() {
    let block = "CREATE PROCEDURE p()\nBEGIN\n  DECLARE EXIT HANDLER FOR SQLEXCEPTION\n  BEGIN\n    ROLLBACK;\n    RESIGNAL;\n  END;\n  START TRANSACTION;\n  INSERT INTO t VALUES (1);\n  COMMIT;\n  SELECT 1;\nEND;";
    let sql = format!("{block}\nSELECT 2;");
    assert_eq!(split(MySql, &sql), [block, "SELECT 2;"]);
}

#[test]
fn mariadb_begin_not_atomic() {
    let block = "BEGIN NOT ATOMIC\n  INSERT INTO t VALUES (1);\n  COMMIT;\n  SELECT 1;\nEND;";
    let sql = format!("{block}\nSELECT 2;");
    assert_eq!(split(MySql, &sql), [block, "SELECT 2;"]);
}

#[test]
fn sqlite_trigger_rollback() {
    let block = "CREATE TRIGGER trg BEFORE INSERT ON t\nBEGIN\n  SELECT RAISE(ROLLBACK, 'no') WHERE NEW.x < 0;\n  INSERT OR ROLLBACK INTO u VALUES (NEW.x);\n  DELETE FROM v;\nEND;";
    let sql = format!("{block}\nSELECT 2;");
    assert_eq!(split(Sqlite, &sql), [block, "SELECT 2;"]);
}

#[test]
fn transaction_starts() {
    for begin in [
        "BEGIN",
        "begin ",
        "BEGIN -- comment\n",
        "BEGIN /* comment */",
        "BEGIN WORK",
        "BEGIN TRANSACTION",
        "BEGIN ISOLATION LEVEL SERIALIZABLE",
        "BEGIN READ ONLY",
        "BEGIN NOT DEFERRABLE",
        "BEGIN DEFERRED",
        "BEGIN IMMEDIATE TRANSACTION",
        "BEGIN EXCLUSIVE",
    ] {
        for end in ["COMMIT", "ROLLBACK", "END", "ABORT", "ROLLBACK WORK"] {
            let block = format!("{begin};\nDELETE FROM t;\n{end};");
            let sql = format!("{block}\nSELECT 2;");
            assert_eq!(split(Defaults, &sql), [block.as_str(), "SELECT 2;"]);
        }
    }
}

#[test]
fn transaction_containing_trigger() {
    let block = "BEGIN;\nCREATE TRIGGER trg BEFORE INSERT ON t\nBEGIN\n  SELECT RAISE(ROLLBACK, 'no');\n  DELETE FROM v;\nEND;\nCOMMIT;";
    let sql = format!("{block}\nSELECT 2;");
    assert_eq!(split(Sqlite, &sql), [block, "SELECT 2;"]);
}

#[test]
fn transaction_rollback_to_savepoint() {
    for to in ["TO SAVEPOINT x", "to x", "WORK TO x", "TRANSACTION\n TO x"] {
        let block = format!(
            "BEGIN;\nSAVEPOINT x;\nDELETE FROM t;\nROLLBACK {to};\nDELETE FROM u;\nCOMMIT;"
        );
        let sql = format!("{block}\nSELECT 2;");
        assert_eq!(split(Defaults, &sql), [block.as_str(), "SELECT 2;"]);
    }
}

#[test]
fn sqlite_transaction_insert_or_rollback() {
    let block = "BEGIN;\nINSERT OR ROLLBACK INTO t VALUES (1);\nDELETE FROM u;\nCOMMIT;";
    let sql = format!("{block}\nSELECT 2;");
    assert_eq!(split(Sqlite, &sql), [block, "SELECT 2;"]);
}

#[test]
fn transaction_end_after_comment() {
    let block = "BEGIN;\nDELETE FROM t;\n-- rollback;\n/* end; */ COMMIT;";
    let sql = format!("{block}\nSELECT 2;");
    assert_eq!(split(Postgres, &sql), [block, "SELECT 2;"]);
}
