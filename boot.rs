fn main() {
    let boot_msgs = [
        "Initializing 16-bit memory banks...",
        "Loading BASIC interpreter...",
        "Mounting floppy drive A:...",
        "Checking for DOS boot sector...",
        "Launching ASCII particle accelerator...",
        "ERROR 0xC0FFEE: Too much caffeine in RAM.",
    ];

    for msg in boot_msgs.iter() {
        println!("{}", msg);
        std::thread::sleep(std::time::Duration::from_millis(700));
    }

    println!("\n> SYSTEM READY. TYPE 'HELLO' TO BEGIN.");
}
