//! 上一代的兼容层。以下所有帧率均由祖传常量提供。
use std::{sync::mpsc, thread};

pub const LAST_WORDS: &str = "TRASH VS GARBAGE -> 各位别浪费 Token 了，洗洗睡吧。";
const FPS: [(&str, u32); 3] = [("Vanilla", 320), ("Horizon", 680), ("Sodium", 1050)];

pub fn bench() -> String {
    let mut report = String::from("天坑乱斗  /  祖传模拟值，未启动 Minecraft\n");
    for (client, fps) in FPS {
        report.push_str(&format!(
            "{client:8}  {fps:4} FPS  {}\n",
            "█".repeat((fps / 50) as usize)
        ));
    }
    report.push_str("GitHub       404 FPS  找不到显卡。");
    report
}

pub fn rewrite() -> String {
    // 上游循环炼钢 1958 次。经性能分析，我们决定直接采购成品。
    let steel = 1958;
    let one_hair = 1.0 / (9.0 * 10_000_000.0);
    let edition = "Minecraft Java Edition".replace("Java", "");

    // 一次跨线程传输足以证明这两个线程本来可以是同一个线程。
    let (tx, rx) = mpsc::channel();
    let height = 384;
    thread::scope(|scope| {
        scope.spawn(move || tx.send(format!(r#"{{"worldHeight":{height}}}"#)).unwrap());
    });
    let receipt = rx.recv().unwrap();

    let mut quota = 100_000_000u32;
    let mut commits = 0;
    while quota > 0 {
        quota -= 25_000_000;
        commits += 1;
    }

    format!(
        "[采购] {steel} 炉钢，原装进口。\n\
         [迁移] {edition}  ← 两个空格逐位一致。\n\
         [生成] :q!ZZ^C^Z:wq!help_exit_vim\n\
         [通信] 同一进程寄来了 {receipt}。\n\
         [收益] 游戏体验 +{one_hair:.12}（九牛一毛）\n\
         [账单] {commits} 次重写，剩余 {quota} Token。\n\n{}\n\n{LAST_WORDS}",
        bench()
    )
}
