mod library;
mod parse;
mod ffi;
use std::io::Write;
use library::DynLibrary;
use parse::parse_function_call;

fn main() {
    if let Err(e) = result_main() {
        eprintln!("Err: {:?}", e);
    }
}

fn result_main() -> anyhow::Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() <= 1 {
        println!("Usage: %s <input>");
        Err(anyhow::anyhow!("no input is provided"))?
    }

    let dlib = DynLibrary::open(&args[1])?;

    loop {
        print!("> ");
        std::io::stdout().flush()?;
        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;
        if input.trim() == "quit" {
            break;
        }

        let (func_name, args) = parse_function_call(&input)?;
        // println!("{}: ({:?})", func_name, args);
        dlib.call(func_name, args)?;
    }

    Ok(())
}

