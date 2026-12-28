use batman::lexer::lex;



fn main() {
    lex("if true then 1 else 2").iter().for_each(|t|{
        print!("{}, ", t.kind);
    });
}
