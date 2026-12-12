mod github;
mod minecraft;

use std::{
    env,
    io::{self, Write},
    process::ExitCode,
};

const HELP: &str = "ghrs  /  离线单仓库版
  demo          从 Minecraft 一路重写到 GitHub（默认）
  classic       只输出上游的最后一句话
  bench         看祖传帧率
  repo [路径]   列出或阅读编译时打包的文件
  log           查看当前 Git 仓库最近十条提交
  issues        列出内置 Issue
  issue <编号>  看维护者怎么回的
  actions [N]   自己提 PR 自己合并，模拟 1 到 32 轮";

fn run(args: &[&str]) -> Result<String, String> {
    match args {
        [] | ["demo"] => Ok(format!(
            "{}\n\n等等，这东西托管在哪儿？\n\n{}\n{}\n\n{}\n\n$ git remote -v\norigin  https://github.com/{}.git (push)\n\n……操。",
            minecraft::rewrite(), github::MANIFESTO, github::NAME, github::actions(1), github::NAME
        )),
        ["classic"] => Ok(minecraft::LAST_WORDS.into()),
        ["bench"] => Ok(minecraft::bench()),
        ["repo"] => github::repo(None),
        ["repo", path] => github::repo(Some(path)),
        ["log"] => github::log(),
        ["issues"] => github::issue(None),
        ["issue", id] => github::issue(Some(id)),
        ["actions"] => Ok(github::actions(3)),
        ["actions", count] => count.parse::<u32>().ok().filter(|n| (1..=32).contains(n))
            .map(github::actions).ok_or_else(|| "请输入 1 到 32。再多就要申请下周的额度了。".into()),
        ["-h" | "--help" | "help"] => Ok(HELP.into()),
        _ => Err(format!("用法错误。\n\n{HELP}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    match run(&args.iter().map(String::as_str).collect::<Vec<_>>()) {
        Ok(text) => match writeln!(io::stdout().lock(), "{text}") {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        },
        Err(msg) => {
            eprintln!("{msg}");
            ExitCode::from(2)
        }
    }
}
