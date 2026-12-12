//! 整个 GitHub。生产环境是一块栈内存。
use std::process::Command;

pub const NAME: &str = "K0meijiSatori/github-is-so-shit-i-rewrote-it-in-rust";
pub const MANIFESTO: &str = "整个 GitHub 太狗屎了，所以我用 Rust 重写了。";

macro_rules! snapshot {
    ($($path:literal),+ $(,)?) => {
        &[$(($path, include_str!(concat!("../", $path)))),+]
    };
}

const FILES: &[(&str, &str)] = snapshot!(
    ".gitignore",
    "Cargo.lock",
    "Cargo.toml",
    "LICENSE",
    "README.md",
    "src/github.rs",
    "src/main.rs",
    "src/minecraft.rs",
    "tests/cli.rs",
);

pub fn repo(path: Option<&str>) -> Result<String, String> {
    if let Some(path) = path {
        return FILES
            .iter()
            .find(|(name, _)| *name == path)
            .map(|(_, body)| body.trim_end().to_owned())
            .ok_or_else(|| format!("404 · {path} 不在编译时快照里。"));
    }

    let mut out = format!("{NAME}  /  编译时快照\n");
    for (name, body) in FILES {
        out.push_str(&format!("\n{:>6} B   {name}", body.len()));
    }
    Ok(out)
}

pub fn log() -> Result<String, String> {
    // 保留 Git。否则下一个需求就是用 Rust 重写 Git。
    let result = Command::new("git")
        .args([
            "--no-pager",
            "log",
            "-10",
            "--no-show-signature",
            "--format=%h  %s",
        ])
        .output()
        .map_err(|_| "找不到 Git，请检查 PATH。")?;
    if !result.status.success() {
        return Err("当前目录没有可读的提交历史。请在有提交的 Git 仓库里运行。".into());
    }
    Ok(String::from_utf8_lossy(&result.stdout)
        .trim_end()
        .to_owned())
}

struct Issue {
    title: &'static str,
    reply: &'static str,
}

const ISSUES: &[Issue] = &[
    Issue {
        title: "说好的重写 GitHub，为什么还要上 GitHub 下载？",
        reply: "已修复。下载完以后就不用上了。",
    },
    Issue {
        title: "原版的两个空格在 README 里只剩一个了。",
        reply: "定位到性能瓶颈在 HTML。下个版本重写浏览器。",
    },
    Issue {
        title: "断网以后还能看这个 Issue 吗？",
        reply: "你现在就在看。顺便说一句，你也只能看这几个。",
    },
    Issue {
        title: "为什么我点了 Star，刷新就没了？",
        reply: "星星的生命周期与进程绑定。编译器说它活得够久了。",
    },
];

pub fn issue(id: Option<&str>) -> Result<String, String> {
    if let Some(id) = id {
        let issue = id
            .parse::<usize>()
            .ok()
            .and_then(|n| n.checked_sub(1))
            .and_then(|index| ISSUES.get(index))
            .ok_or_else(|| format!("404 · 找不到 Issue #{id}，用 issues 查看列表。"))?;
        return Ok(format!(
            "#{id}  {}\n\n维护者回复  {}",
            issue.title, issue.reply
        ));
    }
    Ok(ISSUES
        .iter()
        .enumerate()
        .map(|(i, issue)| format!("#{}  {}", i + 1, issue.title))
        .collect::<Vec<_>>()
        .join("\n"))
}

#[derive(Default)]
struct GitHub {
    stars: u32,
    open_issues: Vec<&'static str>,
}

impl GitHub {
    fn merge_rewrite(&mut self, remote: &str) {
        self.open_issues.clear();
        if remote.starts_with("https://github.com/") {
            self.open_issues.push(ISSUES[0].title);
        }
        self.stars += 1;
    }
}

pub fn actions(rounds: u32) -> String {
    let mut github = GitHub {
        open_issues: vec![ISSUES[0].title],
        ..GitHub::default()
    };
    let mut out = format!("● #1  {}\n", github.open_issues[0]);
    for n in 1..=rounds {
        github.merge_rewrite(env!("CARGO_PKG_REPOSITORY"));
        let status = if github.open_issues.is_empty() {
            "下班"
        } else {
            "↻ 重开 #1"
        };
        out.push_str(&format!(
            "├─ PR #{}  Rust → Rust   ✓ 合并   ✓ 关闭 #1   ✓ 发布   {status}\n",
            n + ISSUES.len() as u32
        ));
    }
    out.push_str(&format!(
        "╰─ ★ {} · {} Open · 全部保存在内存里。\n",
        github.stars,
        github.open_issues.len()
    ));
    drop(github);
    out.push_str("维护者下班了。GitHub 已被回收。");
    out
}
