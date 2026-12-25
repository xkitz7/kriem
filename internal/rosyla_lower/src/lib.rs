use rosyla_parse::{Ast, Expr, Stmt};

pub fn emit_llvm_ir(ast: &Ast) -> String {
    let mut ir = String::from(
        "; ModuleID = 'kriem'\nsource_filename = \"main.km\"\n\ndefine i32 @main() {\nentry:\n",
    );

    let mut string_index = 0;
    let statements = ast
        .functions
        .iter()
        .find(|function| function.name == "main")
        .map(|function| function.body.as_slice())
        .unwrap_or(ast.statements.as_slice());

    for (index, statement) in statements.iter().enumerate() {
        match statement {
            Stmt::Let { name, value, .. } => {
                let value = match value {
                    Expr::Integer(value) => value
                        .parse::<i64>()
                        .ok()
                        .map_or("0".to_owned(), |value| value.to_string()),
                    _ => "0".to_owned(),
                };
                ir.push_str(&format!(
                    "  %slot{} = alloca i64, align 8\n  store i64 {}, i64* %slot{}, align 8\n",
                    index, value, index
                ));
                let _ = name;
            }
            Stmt::Expr(Expr::Call { callee, args }) => {
                if matches!(callee.as_ref(), Expr::Identifier(name) if name == "std::println")
                    && args.len() == 1
                {
                    if let Expr::String(text) = &args[0] {
                        ir.insert_str(
                            ir.find("define i32 @main()").unwrap(),
                            &format!(
                                "@.kriem.str{} = private unnamed_addr constant [{} x i8] c\"{}\\00\", align 1\n",
                                string_index,
                                text.len() + 1,
                                text.replace('\\', "\\\\").replace('"', "\\22")
                            ),
                        );
                        ir.push_str(&format!(
                            "  call i32 (i8*, ...) @printf(i8* getelementptr inbounds ([{} x i8], [{} x i8]* @.kriem.str{}, i32 0, i32 0))\n",
                            text.len() + 1,
                            text.len() + 1,
                            string_index
                        ));
                        ir.push_str("  call i32 @putchar(i32 10)\n");
                        string_index += 1;
                    }
                }
            }
            _ => {}
        }
    }

    let declaration_pos = ir.find("define i32 @main()").unwrap();
    ir.insert_str(declaration_pos, "declare i32 @printf(i8*, ...)\ndeclare i32 @putchar(i32)\n\n");
    ir.push_str("  ret i32 0\n}\n");
    ir
}

#[cfg(test)]
mod tests {
    use super::emit_llvm_ir;
    use rosyla_parse::{Ast, Expr, Stmt};

    #[test]
    fn emits_alloca_for_integer_let() {
        let ast = Ast {
            statements: vec![Stmt::Let {
                mutable: false,
                name: "count".to_owned(),
                value: Expr::Integer("1".to_owned()),
            }],
            functions: Vec::new(),
        };
        let ir = emit_llvm_ir(&ast);
        assert!(ir.contains("define i32 @main()"));
        assert!(ir.contains("store i64 1"));
        assert!(ir.contains("ret i32 0"));
    }
}
