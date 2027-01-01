use batman::lexer::lex;

const SRC: &str = include_str!("../examples/if.goth");


fn main() {
    lex(SRC).iter().for_each(|t|{
        print!("{}, ", t.kind);
    });
}
