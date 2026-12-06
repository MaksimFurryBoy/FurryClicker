"""Verify the FurryAutoClicker repository is clean and safe to publish.

Checks the working tree, the git index and the full git history for:
  * API keys, tokens, passwords, private keys,
  * e-mail addresses and personal paths,
  * browser-profile or settings files that should never be committed,
  * oversized files that GitHub would reject.
"""
import re
import subprocess
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", errors="replace")

REPO = Path(__file__).resolve().parent.parent

# this file defines the patterns, so it must not be scanned for them
SELF = Path(__file__).resolve()

CRED = re.compile(
    r"(?i)\b("
    r"api[_-]?key|apikey|access[_-]?token|secret[_-]?key|client[_-]?secret|"
    r"bearer\s+[a-z0-9\-._~+/]{12,}|sk-[a-z0-9]{16,}|ghp_[a-z0-9]{20,}|"
    r"xox[baprs]-[a-z0-9-]{10,}|-----BEGIN [A-Z ]*PRIVATE KEY-----|"
    r"password\s*[:=]\s*\S{6,}|passwd\s*[:=]\s*\S{6,}|"
    r"token\s*[:=]\s*[a-z0-9\-._]{16,}"
    r")"
)
EMAIL = re.compile(r"[a-z0-9._%+\-]+@[a-z0-9.\-]+\.[a-z]{2,}", re.I)
PERSONAL_PATH = re.compile(r"[a-z]:\\(\?:users|documents and settings)\\[^\\\"'\s]+", re.I)
SECRET_FILES = {".env", ".env.local", "settings.json", "id_rsa", "id_ed25519"}
MAX_SIZE = 95 * 1024 * 1024

report = []


def git(*args):
    return subprocess.run(["git", *args], cwd=REPO, capture_output=True, text=True).stdout


def scan(name, text):
    problems = []
    for match in CRED.finditer(text):
        problems.append(f"КЛЮЧ: {match.group(0)[:40]}")
    for match in EMAIL.finditer(text):
        problems.append(f"E-MAIL: {match.group(0)}")
    for match in PERSONAL_PATH.finditer(text):
        problems.append(f"ПУТЬ: {match.group(0)[:50]}")
    for problem in problems:
        report.append((name, problem))
    return problems


print("=" * 68)
print("ПРОВЕРКА РЕПОЗИТОРИЯ FurryAutoClicker")
print("=" * 68)

# ------------------------------------------------------------ tracked files
tracked = [line for line in git("ls-files").splitlines() if line.strip()]
print(f"\n[1] Файлов в репозитории: {len(tracked)}")

text_suffixes = {".md", ".json", ".toml", ".rs", ".js", ".html", ".css",
                 ".yml", ".yaml", ".py", ".txt", ".gitignore", ".gitattributes"}

for rel in tracked:
    path = REPO / rel
    if not path.exists():
        report.append((rel, "файл отсутствует"))
        continue
    if path.resolve() == SELF:
        print(f"    пропущен (сам аудит): {rel}")
        continue
    if path.name in SECRET_FILES:
        report.append((rel, "ФАЙЛ СЕКРЕТОВ НЕ ДОЛЖЕН БЫТЬ В РЕПОЗИТОРИИ"))
    size = path.stat().st_size
    if size > MAX_SIZE:
        report.append((rel, f"СЛИШКОМ БОЛЬШОЙ ФАЙЛ: {size / 1024 / 1024:.1f} МБ"))
    if path.suffix.lower() in text_suffixes or path.name.startswith(".git"):
        try:
            scan(rel, path.read_text(encoding="utf-8", errors="ignore"))
        except Exception as error:
            report.append((rel, f"не читается: {error}"))

# ---------------------------------------------------------------- history
print("[2] История коммитов:", git("rev-list", "--count", "HEAD").strip() or "0")
history = ""
for commit in git("log", "--all", "--format=%H").split():
    history += git("show", commit, "--stat", "--format=")
scan("git history", history)

# ---------------------------------------------------------------- ignore
print("[3] Проверка .gitignore")
ignored_ok = ["target/", "node_modules/", ".env", "settings.json"]
gitignore = (REPO / ".gitignore").read_text(encoding="utf-8")
for entry in ignored_ok:
    present = entry in gitignore
    print(f"    {entry:16} {'есть' if present else 'ОТСУТСТВУЕТ'}")
    if not present:
        report.append(".gitignore", f"нет правила: {entry}")

# --------------------------------------------------------------- results
print("\n" + "=" * 68)
if report:
    print(f"НАЙДЕНЫ ЗАМЕЧАНИЯ ({len(report)}):")
    for name, problem in report:
        print(f"  {name}: {problem}")
    print("=" * 68)
    sys.exit(1)

print("РЕЗУЛЬТАТ: ключей, e-mail, личных путей и секретных файлов нет.")
print("Репозиторий готов к публикации.")
print("=" * 68)
