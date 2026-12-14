use std::error::Error;
use std::path::{Path, PathBuf};
use std::fs::{create_dir_all, copy};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    // args[0]은 프로그램 경로, args[1]이 "save", args[2]가 파일 경로
    // 1. 인자가 모자라거나 args[1]이 "save"가 아니면 사용법을 찍고 끝내기
    if args.len() < 3 || args[1] != "save" {
        eprintln!("usage: bak save <file>");
        return Ok(());
    }
    // 2. save를 불러서 백업 경로 받기
    let dest = save(Path::new(&args[2]))?;
    // 3. "saved: 경로" 출력하고 성공으로 끝내기
    println!("saved: {}", dest.display());
    Ok(())
}

/// 백업 폴더 경로(~/bak)를 돌려준다
fn backup_dir() -> Result<PathBuf, Box<dyn Error>> {
    let home = std::env::home_dir().ok_or("홈 폴더를 찾을 수 없음")?;
    let p = home.join("bak");
    Ok(p)
}

/// source를 백업 폴더에 "파일명.YYYYMMDDHHMMSS"로 복사하고, 만든 백업 경로를 돌려준다
fn save(source: &Path) -> Result<PathBuf, Box<dyn Error>> {
    // 1. source가 파일이 아니면 에러
    if !source.is_file() {
        return Err(format!("파일이 없습니다: {}", source.display()).into());
    }
    // 2. 파일 이름 꺼내기 (Option → ok_or)
    let file_name = source.file_name().ok_or("파일 이름을 알 수 없습니다")?.to_string_lossy();
    // 3. 타임스탬프 문자열 만들기
    let now = chrono::Local::now().format("%Y%m%d%H%M%S").to_string();
    // 4. 백업 폴더 경로 얻기 (backup_dir 호출)
    let backup_path = backup_dir()?;
    // 5. 대상 경로 = 백업 폴더 + "파일이름.타임스탬프"
    //    이미 있으면 "파일이름.타임스탬프-2", "-3", ...
    let mut dest = backup_path.join(format!("{}.{}", file_name, now));
    let mut n = 2;
    while dest.exists() {
        dest = backup_path.join(format!("{}.{}-{}", file_name, now, n));
        n += 1;
    }
    // 6. 백업 폴더가 없으면 만들기
    create_dir_all(&backup_path)?;
    // 7. 복사
    copy(source, &dest)?;
    // 8. 대상 경로 돌려주기
    Ok(dest)
}
