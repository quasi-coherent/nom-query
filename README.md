<h1 align="center">nom-sql</h1>
<br />
<div align="center">
  <!-- Version -->
  <a href="https://crates.io/crates/nom-sql">
    <img src="https://img.shields.io/crates/v/nom-sql.svg?style=flat-square"
    alt="Crates.io version" /></a>
  <!-- Docs -->
  <a href="https://docs.rs/nom-sql">
    <img src="https://img.shields.io/badge/docs-latest-blue.svg?style=flat-square" alt="docs.rs docs" /></a>
</div>

A [`nom`] parser library for SQL.

See the [documentation][docs] for more.

## Usage

Add the following to your Cargo.toml:

```toml
nom-sql = "0.1.0"
```

### Statements

`nom-sql` provides a parser combinator `statement` that can be used to parse individual SQL
statements:

```rust
use nom_sql::Parser as _;
use nom_sql::bytes::complete::statement;
use nom_sql::dialect::Postgres;

const SQL: &str = "SELECT 1; SELECT /* comment; block */ 1;";
// Tuple of (remainder after parse, parsed statement):
let (_rest, stat) = statement(&Postgres).parse(SQL).unwrap();
assert_eq!("SELECT 1;", stat);
```

and a parser iterator

```rust
use nom_sql::Statement;

Statement::postgres().iter_statements(SQL).for_each(|r| {
    println!("{}", r?);
});
```

See the [examples][eg] for more example use.

[`nom`]: https://docs.rs/nom/8.0.0/nom/
[docs]:  https://docs.rs/nom-sql/latest/nom_sql/
[eg]: https://github.com/quasi-coherent/nom-sql/tree/master/examples
