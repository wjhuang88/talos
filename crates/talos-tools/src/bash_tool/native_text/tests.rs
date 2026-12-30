use super::NativeText::{self, Gbk, PythonUtf8, System, Utf8};
use super::PythonIo;

fn automatic(source: &str, inherited: Option<&str>) -> NativeText {
    NativeText::select(
        source,
        PythonIo::from_env(inherited.map(std::ffi::OsStr::new)),
        false,
    )
}

const ORIGINAL: &str = r#"$env:PYTHONIOENCODING = 'utf-8'
$code = 'import sys; s=chr(20013)+chr(25991); print(s*2,flush=True); print(s*3,file=sys.stderr); sys.exit(0)'
python -B -S -c $code 2>&1 | Select-Object -Last 6"#;

#[test]
fn default_matches_the_whole_text_invocation() {
    for (source, expected) in [
        (ORIGINAL, Utf8),
        (
            "python -c \"print('中文')\" 2>&1|select -Last 6",
            PythonUtf8,
        ),
        (
            "py -3.14 -u -c 'print(1)' | Select-Object -First 1",
            PythonUtf8,
        ),
        ("python3 -m unittest -v", PythonUtf8),
        ("python -c 'print(''中文'')' | select -Last 1", PythonUtf8),
        ("& 'C:\\Tools x\\Python.exe' -X utf8 script.py", PythonUtf8),
        ("python.exe .\\a.py 'x; y' 2>&1", PythonUtf8),
        ("node -e 'console.log(1)' 2>&1 | select -Last 2", Utf8),
        ("NODE.EXE app.js", Utf8),
    ] {
        assert_eq!(automatic(source, None), expected, "{source}");
    }
}

#[test]
fn declared_streams_and_passthrough_are_independent() {
    for (suffix, raw_out, raw_err) in [
        ("", true, true),
        (" 2>&1", true, false),
        (" | select -First 2", false, true),
        (" 2>&1 | Select-Object -Last 6", false, false),
    ] {
        let expected = Gbk { raw_out, raw_err };
        let source = format!("python app.py{suffix}");
        for codec in ["gbk", "CP936", "gbk:replace"] {
            assert_eq!(automatic(&source, Some(codec)), expected);
            let cmd = format!("$Env:PythonIOEncoding=\"{codec}\"; {source}");
            assert_eq!(automatic(&cmd, Some("utf-8")), expected);
        }
        assert_eq!(automatic(&source, Some("utf_8:strict")), Utf8);
    }
    assert_eq!(automatic(ORIGINAL, Some("gbk")), Utf8);
    assert_eq!(automatic("python a.py", Some("latin-1")), System);
    assert_eq!(automatic("node a.js", Some("gbk")), Utf8);
}

#[test]
fn ambiguous_source_and_non_text_forms_stay_on_the_system_path() {
    for cmd in [
        "Write-Output 'python a.py'",
        "python a.py; cmd /c legacy",
        "python a.py | python b.py",
        "node a.js | ForEach-Object { python b.py }",
        "Write-Output x | python app.py",
        "$PID='print(123)'; python -c $PID",
        "$OutputEncoding='x'; python -c $OutputEncoding",
        "$code='x'; python -m $code",
        "$code='x'; node -e $code",
        "python foo.py | select -Last 1 -Last 2",
        "python foo.py | select -Last 2147483648",
        "python foo.py | select -Skip -1",
        "python -m -E",
        "py app.py",
        "py -3 app.py",
        "py -c 'print(1)'",
        "& 'C:\\Tools\\python' a.py",
        "& 'C:\\*\\node.exe' a.js",
        "python -E a.py",
        "python -I -c 'print(1)'",
        "python -BE a.py",
        "python -X utf8=0 a.py",
        "python -c $unknown",
        "python -c \"$(cmd.exe /d /c other)\"",
        "python -c 'example’ ; cmd.exe /c other; #'",
        "python -c 'bad",
        "python --% -c foo",
        "python a.py > result",
        "python .\\tools\\a.py | select -Last 1; Write-Output hi",
        "python a.py | select -Last 2 $(cmd.exe /c other)",
        "python a.py\ncmd.exe /c legacy",
        "python a.py # ; node a.js",
        "pythonw.exe a.py",
        "pYthon.cmd a.py",
        "notpython a.py",
        "& $exe a.py",
        "& 'x.cmd' python a.py",
        "function python { 'local' }; python a.py",
        "$env:PYTHONIOENCODING='utf-8'; cmd.exe /c legacy",
        "$env:PYTHONIOENCODING='gbk'; node a.js",
        "$env:PYTHONIOENCODING='latin1'; python a.py",
        "$env:PYTHONIOENCODING=$value; python a.py",
        "$env:PYTHONIOENCODING='gbk';$env:PYTHONIOENCODING='utf-8';python a.py",
        "Get-Command python",
        "cmd.exe /c native.cmd",
        "cat a",
        "",
        "node",
    ] {
        assert_eq!(automatic(cmd, None), System, "{cmd}");
    }
}

#[test]
fn explicit_and_automatic_scopes_are_bound_separately() {
    let explicit = NativeText::select(ORIGINAL, PythonIo::Gbk, true);
    assert_eq!(explicit.scope(), Some("native-utf-8"));
    assert_eq!(System.scope(), None);
    let modes = [
        explicit,
        Utf8,
        PythonUtf8,
        Gbk {
            raw_out: true,
            raw_err: true,
        },
    ];
    for (i, mode) in modes.iter().enumerate() {
        assert!(mode.scope().is_some());
        assert!(modes[..i].iter().all(|m| m.scope() != mode.scope()));
    }
}
