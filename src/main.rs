use clap::Parser;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, BufRead, Read, Write};
use std::path::PathBuf;
use zip::ZipArchive;

/// CLI 参数结构
#[derive(Parser, Debug)]
#[command(name = "moyu")]
#[command(author = "moyu user")]
#[command(version = "0.1.0")]
#[command(about = "一个简单的命令行阅读工具", long_about = None)]
struct Args {
    #[arg(short, long)]
    file: PathBuf,

    #[arg(short, long, default_value = "1")]
    lines: usize,

    #[arg(long)]
    reset: bool,
}

#[derive(Serialize, Deserialize, Debug, Default)]
struct ReadingProgress {
    file_path: String,
    position: usize,  // 当前段落索引
    total_paragraphs: usize,
}

fn get_progress_file(file_path: &PathBuf) -> PathBuf {
    let mut progress_path = file_path.clone();
    progress_path.set_extension("moyu_progress");
    progress_path
}

fn read_paragraphs(file_path: &PathBuf) -> io::Result<Vec<String>> {
    let ext = file_path.extension().and_then(|s| s.to_str()).unwrap_or("");

    if ext.eq_ignore_ascii_case("epub") {
        read_epub_paragraphs(file_path)
    } else {
        read_txt_paragraphs(file_path)
    }
}

fn read_txt_paragraphs(file_path: &PathBuf) -> io::Result<Vec<String>> {
    let content = fs::read_to_string(file_path)?;
    let paragraphs: Vec<String> = content
        .split("\n\n")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    Ok(paragraphs)
}

fn read_epub_paragraphs(file_path: &PathBuf) -> io::Result<Vec<String>> {
    let file = fs::File::open(file_path)?;
    let mut archive = ZipArchive::new(file)?;

    let mut all_text = String::new();

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        if entry.name().ends_with(".xhtml") || entry.name().ends_with(".html") || entry.name().ends_with(".htm") {
            let mut html_bytes = Vec::new();
            entry.read_to_end(&mut html_bytes)?;

            // 尝试 UTF-8，如果失败则尝试 GBK/GB2312（中文电子书常见编码）
            let html = match String::from_utf8(html_bytes.clone()) {
                Ok(s) => s,
                Err(_) => {
                    // 尝试使用 encoding_rs 或手动转换
                    // 这里简单处理：将无法解析的字节替换为?
                    String::from_utf8_lossy(&html_bytes).into_owned()
                }
            };

            // 替换常见的 HTML 标签为换行
            let text = html
                .replace("<br>", "\n")
                .replace("</p>", "\n\n")
                .replace("</div>", "\n\n")
                .replace("</h1>", "\n\n")
                .replace("</h2>", "\n\n")
                .replace("</h3>", "\n\n")
                .replace("</h4>", "\n\n")
                .replace("</h5>", "\n\n")
                .replace("</h6>", "\n\n")
                .replace("</li>", "\n")
                .replace("</tr>", "\n")
                .replace("&nbsp;", " ")
                .replace("&amp;", "&")
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&quot;", "\"");

            // 移除所有剩余的 HTML 标签
            let text = Regex::new(r"<[^>]*>").unwrap().replace_all(&text, "");

            all_text.push_str(&text);
            all_text.push_str("\n\n");
        }
    }

    // 将整个文本按段落分割
    let paragraphs: Vec<String> = all_text
        .split("\n\n")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    Ok(paragraphs)
}

fn save_progress(progress_file: &PathBuf, progress: &ReadingProgress) -> io::Result<()> {
    let json = serde_json::to_string_pretty(progress)?;
    fs::write(progress_file, json)?;
    Ok(())
}

fn load_progress(progress_file: &PathBuf) -> io::Result<Option<ReadingProgress>> {
    if !progress_file.exists() {
        return Ok(None);
    }
    let json = fs::read_to_string(progress_file)?;
    let progress = serde_json::from_str(&json)?;
    Ok(Some(progress))
}

const LOG_CONTENT: &str = r#"[2026-01-09 14:05:37,260][main][INFO][com.alibaba.spring.util.BeanRegistrar.registerInfrastructureBean(BeanRegistrar.java:67)] The Infrastructure bean definition [Root bean: class [org.apache.dubbo.config.spring.context.DubboLifecycleComponentApplicationListener]; scope=; abstract=false; lazyInit=null; autowireMode=0; dependencyCheck=0; autowireCandidate=true; primary=false; factoryBeanName=null; factoryMethodName=null; initMethodName=null; destroyMethodName=nullwith name [dubboLifecycleComponentApplicationListener] has been registered.
[2026-01-09 14:05:37,261][main][INFO][com.alibaba.spring.util.BeanRegistrar.registerInfrastructureBean(BeanRegistrar.java:67)] The Infrastructure bean definition [Root bean: class [org.apache.dubbo.config.spring.context.DubboBootstrapApplicationListener]; scope=; abstract=false; lazyInit=null; autowireMode=0; dependencyCheck=0; autowireCandidate=true; primary=false; factoryBeanName=null; factoryMethodName=null; initMethodName=null; destroyMethodName=nullwith name [dubboBootstrapApplicationListener] has been registered.
[2026-01-09 14:05:37,262][main][INFO][com.alibaba.spring.util.BeanRegistrar.registerInfrastructureBean(BeanRegistrar.java:67)] The Infrastructure bean definition [Root bean: class [org.apache.dubbo.config.spring.beans.factory.config.DubboConfigDefaultPropertyValueBeanPostProcessor]; scope=; abstract=false; lazyInit=null; autowireMode=0; dependencyCheck=0; autowireCandidate=true; primary=false; factoryBeanName=null; factoryMethodName=null; initMethodName=null; destroyMethodName=nullwith name [dubboConfigDefaultPropertyValueBeanPostProcessor] has been registered.
[2026-01-09 14:05:37,957][main][INFO][org.springframework.data.repository.config.RepositoryConfigurationDelegate.multipleStoresDetected(RepositoryConfigurationDelegate.java:249)] Multiple Spring Data modules found, entering strict repository configuration mode!
[2026-01-09 14:05:37,963][main][INFO][org.springframework.data.repository.config.RepositoryConfigurationDelegate.registerRepositoriesIn(RepositoryConfigurationDelegate.java:127)] Bootstrapping Spring Data Redis repositories in DEFAULT mode.
[2026-01-09 14:05:38,336][main][INFO][org.springframework.data.repository.config.RepositoryConfigurationDelegate.registerRepositoriesIn(RepositoryConfigurationDelegate.java:187)] Finished Spring Data repository scanning in 348ms. Found 0 Redis repository interfaces.
[2026-01-09 14:05:38,438][main][WARN][org.springframework.boot.actuate.endpoint.EndpointId.logWarning(EndpointId.java:155)] Endpoint ID 'service-registry' contains invalid characters, please migrate to a valid format.
[2026-01-09 14:05:38,547][main][INFO][com.alibaba.spring.beans.factory.annotation.ConfigurationBeanBindingRegistrar.registerConfigurationBean(ConfigurationBeanBindingRegistrar.java:139)] The configuration bean definition [name : org.apache.dubbo.config.ApplicationConfig#0, content : Root bean: class [org.apache.dubbo.config.ApplicationConfig]; scope=; abstract=false; lazyInit=null; autowireMode=0; dependencyCheck=0; autowireCandidate=true; primary=false; factoryBeanName=null; factoryMethodName=null; initMethodName=null; destroyMethodName=null] has been registered.
[2026-01-09 14:05:38,547][main][INFO][com.alibaba.spring.util.BeanRegistrar.registerInfrastructureBean(BeanRegistrar.java:67)] The Infrastructure bean definition [Root bean: class [com.alibaba.spring.beans.factory.annotation.ConfigurationBeanBindingPostProcessor]; scope=; abstract=false; lazyInit=null; autowireMode=0; dependencyCheck=0; autowireCandidate=true; primary=false; factoryBeanName=null; factoryMethodName=null; initMethodName=null; destroyMethodName=nullwith name [configurationBeanBindingPostProcessor] has been registered.
[2026-01-09 14:05:38,547][main][INFO][com.alibaba.spring.beans.factory.annotation.ConfigurationBeanBindingRegistrar.registerConfigurationBean(ConfigurationBeanBindingRegistrar.java:139)] The configuration bean definition [name : org.apache.dubbo.config.ProtocolConfig#0, content : Root bean: class [org.apache.dubbo.config.ProtocolConfig]; scope=; abstract=false; lazyInit=null; autowireMode=0; dependencyCheck=0; autowireCandidate=true; primary=false; factoryBeanName=null; factoryMethodName=null; initMethodName=null; destroyMethodName=null] has been registered."#;

const LOG_CONTENT2: &str = r#"[2026-01-09 14:05:38,547][main][INFO][com.alibaba.spring.beans.factory.annotation.ConfigurationBeanBindingRegistrar.registerConfigurationBean(ConfigurationBeanBindingRegistrar.java:139)] The configuration bean definition [name : org.apache.dubbo.config.ProtocolConfig#0, content : Root bean: class [org.apache.dubbo.config.ProtocolConfig]; scope=; abstract=false; lazyInit=null; autowireMode=0; dependencyCheck=0; autowireCandidate=true; primary=false; factoryBeanName=null; factoryMethodName=null; initMethodName=null; destroyMethodName=null] has been registered."#;

fn main() -> io::Result<()> {
    let args = Args::parse();

    if !args.file.exists() {
        eprintln!("文件不存在");
        std::process::exit(1);
    }

    let paragraphs = read_paragraphs(&args.file)?;
    if paragraphs.is_empty() {
        println!("文件为空");
        return Ok(());
    }

    let progress_file = get_progress_file(&args.file);
    let mut current_position: usize = 0;

    if !args.reset {
        if let Some(progress) = load_progress(&progress_file)? {
            if progress.file_path == args.file.to_string_lossy().to_string() {
                current_position = progress.position;
            }
        }
    }

    // 主阅读循环
    loop {
        if current_position >= paragraphs.len() {
            println!("[Read]");
            let mut input = String::new();
            io::stdin().lock().read_line(&mut input)?;
            if input.trim().to_lowercase() == "r" {
                current_position = 0;
            } else {
                break;
            }
        }

        let start = current_position * args.lines;
        let end = std::cmp::min(start + args.lines, paragraphs.len());

        // 清屏
        print!("\x1B[2J\x1B[H");
        io::stdout().flush()?;

        // 显示进度
        let progress = format!("[{}/{}]\n{}", end, paragraphs.len(),LOG_CONTENT);
        println!("{}", progress);

        for i in start..end {
            println!("{}", paragraphs[i]);
        }
        println!("{}", LOG_CONTENT2);
        // 等待用户输入
        let mut input = String::new();
        io::stdin().lock().read_line(&mut input)?;

        match input.trim().to_lowercase().as_str() {
            "q" => break,
            "w" | "k" | "\u{1B}[A" => {
                // 回退一页
                if current_position > 0 {
                    current_position = current_position.saturating_sub(1);
                }
                continue;
            }
            "t" => {
                // 显示日志
                print!("\x1B[2J\x1B[H");
                io::stdout().flush()?;
                println!("{}", LOG_CONTENT);
                println!();

                // 等待回车回到阅读
                let mut back = String::new();
                io::stdin().lock().read_line(&mut back)?;
                continue;
            }
            _ => {}
        }

        current_position += 1;
        let progress = ReadingProgress {
            file_path: args.file.to_string_lossy().to_string(),
            position: current_position,
            total_paragraphs: paragraphs.len(),
        };
        let _ = save_progress(&progress_file, &progress);
    }

    // 保存最终进度
    let progress = ReadingProgress {
        file_path: args.file.to_string_lossy().to_string(),
        position: current_position,
        total_paragraphs: paragraphs.len(),
    };
    let _ = save_progress(&progress_file, &progress);

    Ok(())
}