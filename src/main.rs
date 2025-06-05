use std::sync::Arc;
use std::thread;
use wasi_common::sync::WasiCtxBuilder;
use wasmtime::*;

fn main() -> Result<()> {
    // println!("Compiling module...");
    // let engine = Engine::default();
    // let module1 = Module::from_file(&engine, "./hello.wasm")?;
    // let module2 = Module::from_file(&engine, "./hello2.wasm")?;
    // println!("Engine address for module1: {:p}", module1.engine());
    // println!("Engine address for module2: {:p}", module2.engine());
    // println!("Linking module...");
    // let mut linker1 = Linker::new(&engine);
    // wasi_common::sync::add_to_linker(&mut linker1, |s| s)?;

    // println!("Initializing...");
    // let wasi1 = WasiCtxBuilder::new()
    //     .inherit_stdio()
    //     .inherit_args()?
    //     .build();
    // let mut store1 = Store::new(&engine, wasi1);

    // let wasi2 = WasiCtxBuilder::new()
    //     .inherit_stdio()
    //     .inherit_args()?
    //     .build();
    // let mut store2 = Store::new(&engine, wasi2);

    // println!("Instantiating module...");
    // let instance1 = linker1.instantiate(&mut store1, &module1)?;
    // let run1 = instance1.get_typed_func::<(), ()>(&mut store1, "_start")?;
    // run1.call(&mut store1, ())?;

    // let instance2 = linker1.instantiate(&mut store2, &module2)?;
    // let run2 = instance2.get_typed_func::<(), ()>(&mut store2, "_start")?;
    // run2.call(&mut store2, ())?;

    // println!("Done.");
    println!("Compiling module...");
    let engine = Engine::default();
    let module1 = Arc::new(Module::from_file(&engine, "./hello.wasm")?);
    let module2 = Arc::new(Module::from_file(&engine, "./hello2.wasm")?);

    let engine = Arc::new(engine);

    let handles: Vec<_> = [module1, module2]
        .into_iter()
        .map(|module| {
            let engine = engine.clone();
            thread::spawn(move || {
                let wasi = WasiCtxBuilder::new().inherit_stdio().build();
                let mut store = Store::new(&engine, wasi);
                let mut linker = Linker::new(&engine);
                wasi_common::sync::add_to_linker(&mut linker, |s| s).unwrap();
                let instance = linker.instantiate(&mut store, &module).unwrap();
                let run = instance
                    .get_typed_func::<(), ()>(&mut store, "_start")
                    .unwrap();
                run.call(&mut store, ()).unwrap();
            })
        })
        .collect();

    for h in handles {
        h.join().unwrap();
    }

    println!("All modules finished.");
    Ok(())
}
