# Публикация на GitHub — пошагово

## 1. Создай пустой репозиторий

1. Открой https://github.com/new
2. **Repository name:** `FurryClicker`
3. **Visibility:** Public
4. **НЕ ставь** галочки «Add a README», «Add .gitignore», «Choose a license» —
   они уже есть в проекте.
5. Нажми **Create repository**

## 2. Выполни команды

Открой PowerShell в папке проекта:

```powershell
cd "C:\Users\Максим\Desktop\FurryFox\FurryFoxClicker"
```

Сначала проверь, что репозиторий чистый:

```powershell
python tools\audit_repo.py
```

Должно быть: `РЕЗУЛЬТАТ: ключей, e-mail, личных путей и секретных файлов нет.`

Затем привяжи удалённый репозиторий (**замени `ТВОЙ-ЛОГИН`**):

```powershell
git remote add origin https://github.com/ТВОЙ-ЛОГИН/FurryClicker.git
git push -u origin main
```

Git попросит логин и пароль. Вместо пароля нужен **Personal Access Token**:

1. https://github.com/settings/tokens → **Generate new token (classic)**
2. Отметь галочку **`repo`**
3. Срок — на выбор (например, 90 дней)
4. Нажми **Generate token** и скопируй его
5. Вставь его в поле пароля (токен вида `ghp_xxxx...`)

## 3. Проверь результат

Открой `https://github.com/ТВОЙ-ЛОГИН/FurryClicker` — там должны быть
исходники, README с превью, LICENSE и папка `.github/workflows`.

## 4. Сделай релиз с exe

Сборка запускается автоматически при пуше тега:

```powershell
git tag v1.0.0
git push origin v1.0.0
```

GitHub Actions соберёт `FurryClicker.exe` и установщик NSIS, после чего
опубликует их в **Releases**. Следи за прогрессом на вкладке **Actions**.

Через ~10 минут в **Releases** появятся файлы для скачивания.

## Если что-то пошло не так

**`remote origin already exists`**

```powershell
git remote remove origin
git remote add origin https://github.com/ТВОЙ-ЛОГИН/FurryClicker.git
```

**`Authentication failed`** — токен неверный или истёк. Создай новый.

**`rejected — non-fast-forward`** — на GitHub уже есть файлы (например, README).
Удали репозиторий на GitHub и создай заново пустым, либо выполни:

```powershell
git pull origin main --allow-unrelated-histories
git push -u origin main
```

**Файл больше 100 МБ** — GitHub не примет. Проверь:

```powershell
Get-ChildItem -Recurse -File | Where-Object { $_.Length -gt 90MB -and $_.FullName -notmatch '\\target\\|\\node_modules\\|\\.git\\' }
```

Должно быть пусто. Папки `target` и `node_modules` уже в `.gitignore`.

## Что уже готово в проекте

- `README.md` — английский, с превью
- `README.ru.md` — русский
- `LICENSE` — MIT
- `.gitignore` — исключает сборку, зависимости и секреты
- `.github/workflows/build.yml` — автосборка exe и релиз по тегу
- `tools/audit_repo.py` — проверка на ключи перед пушем
