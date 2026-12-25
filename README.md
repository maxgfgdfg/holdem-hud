# holdem-hud

A standalone Texas Hold'em overlay calculator written in Rust with `eframe` and `egui`. It runs as a translucent always-on-top desktop window where you enter cards, pot size, call amount, and opponent count by hand.

It does not read game memory, inject into any process, capture the screen, or send input to another window. All math runs locally from the cards you pick or type.

## What it calculates

- Exact 5-of-7 hand evaluation (High Card through Royal Flush, including the A-2-3-4-5 wheel) with packed `u32` tie-breaking scores.
- Monte Carlo equity simulation (`XorShift64`, 20,000 iterations by default, 1 to 8 opponents) returning win, tie, lose, and total equity percentages.
- Pre-flop starting hand tiers (`Premium`, `Strong`, `Playable`, `Speculative`, `Trash`) and plain-language advice for new players.
- Exact flop and turn outs scanner counting unseen cards that raise your hand category beyond what the board alone makes, with exact 1-card and 2-card hit probabilities.
- Pot odds, required equity, call EV, and a quick action cue (`RAISE / VALUE`, `CALL (+EV)`, `BORDERLINE`, `FOLD (-EV)`).

Note on EV math: `pot` means the current pot on the table including the opponent's bet. Pot odds are `call / (pot + call)`, and call EV is `equity * (pot + call) - call` (equivalently `equity * pot - (1 - equity) * call`), so EV reaches `0.00` right at the break-even equity.

## Interface and shortcuts

- Frameless dark window with a draggable title bar, always-on-top toggle, opacity slider (`50%` to `100%`), compact mode toggle, minimize, close, and `RU / EN` language switch (starts in Russian).
- Beginner Mode (`Новичок` / `Beginner`, on by default) shows a traffic-light verdict (`RAISE` / `CALL` / `FOLD`), a simple win-chance bar, and a short plain explanation of your starting hand, made hand, draws, and bet price. Raw EV and pot-odds numbers stay tucked behind an expandable `Pro math` toggle until you want them, or turn Beginner Mode off to show full Pro stats immediately.
- 1-click Hand Rankings Cheat Sheet (`Шпаргалка` / `Hands`) listing all 10 hands from Royal Flush to High Card with example cards and highlighting your current hand.
- 1-click 52-card grid for Hole 1, Hole 2, Flop 1-3, Turn, and River. Clicking a filled slot or an already placed card clears it.
- Quick text input accepts spaced or compact card strings, case-insensitive, with or without `|`, using either `10` or `T` for tens: for example `As Kh | 10d Js Qh`, `as10h tdjsqh`, `As10h`, or `AsKh`. Press Enter or click `OK` to apply.
- In-window hotkeys when the HUD has focus: `/` focuses quick input, `Backspace` (outside text fields) removes the last filled card from River back to Hole 1, and `Esc` or `Ctrl+R` archives the current hand (if both hole cards are set) and clears the board for a new hand.
- 1-click pot chips (`+100`, `+500`, `+1K`, `+5K`, `0` reset) and `To Call` pot-fraction buttons (`1/3`, `1/2`, `2/3`, `Pot`, `2x`).
- Collapsible hand history storing the last 25 archived hands in memory with cards, equity, pot/call, EV, and action cue. Click any row to load it back onto the board, or click `Clear` to empty the list.
- Windows Cyrillic font loading (`segoeui.ttf`, falling back to `arial.ttf` and `seguisym.ttf` if needed).

## Build and test

Requires Rust (tested with 1.100.1 on `x86_64-pc-windows-gnu`).

```bash
cargo test
cargo build --release
```

The release binary is written to `target/release/holdem-hud.exe`.

## License

MIT, 2026 Elliot Alderson.

---

# holdem-hud (Русский)

Автономный оверлей-калькулятор для техасского холдема на Rust (`eframe` / `egui`). Приложение открывается в полупрозрачном окне поверх других окон. Карты, банк, сумму колла и число оппонентов вы вводите вручную.

Программа не читает память игр, не внедряется в процессы, не делает захват экрана и не автоматизирует действия. Все расчеты выполняются локально только по введенным вами картам.

## Что считает

- Точную оценку лучшей 5-карточной комбинации из 7 карт (от старшей карты до роял-флеша, включая колесо A-2-3-4-5) с упаковкой в `u32` для точного сравнения кикеров.
- Симуляцию эквити методом Монте-Карло (`XorShift64`, по умолчанию 20 000 итераций против 1–8 оппонентов): проценты побед, дележа, поражений и итогового эквити.
- Категорию стартовой руки на префлопе (`Премиум`, `Сильная`, `Играбельная`, `Спекулятивная`, `Слабая`) и простые подсказки для начинающих.
- Точный подсчет аутов на флопе и терне по оставшимся в колоде картам, которые улучшают категорию комбинации выше того, что уже лежит на столе, с точными вероятностями попадания на следующей карте и до ривера.
- Шансы банка, необходимое эквити, матожидание колла (EV) и подсказку по действию (`РЕЙЗ / ВЭЛЬЮ`, `КОЛЛ (+EV)`, `ПОГРАНИЧНО`, `ФОЛД (-EV)`).

Про формулу EV: в поле банка указывается текущий пот с учетом ставки соперника. Шансы банка считаются как `call / (pot + call)`, а EV колла как `equity * (pot + call) - call` (то же самое, что `equity * pot - (1 - equity) * call`). При эквити, равном шансам банка, EV строго равно нулю.

## Интерфейс и горячие клавиши

- Безрамочное темное окно с перетаскиванием за верхнюю панель, закреплением поверх окон, ползунком прозрачности (`50%`–`100%`), компактным режимом, кнопками сворачивания и закрытия, а также переключателем `RU / EN` (по умолчанию `RU`).
- Режим новичка (`Новичок` / `Beginner`, включен по умолчанию) показывает крупный светофор с вердиктом (`РЕЙЗ` / `КОЛЛ` / `ФОЛД`), простую шкалу шанса на победу и понятное объяснение руки, дро и цены колла. Подробные расчеты EV и шансов банка убраны в раскрывающийся блок `Цифры Pro`, либо можно отключить режим новичка и видеть всю статистику сразу.
- Шпаргалка комбинаций в один клик (`Шпаргалка` / `Hands`): все 10 рук от роял-флеша до старшей карты с примерами и подсветкой вашей текущей комбинации.
- Матрица 52 карт в один клик для карманных карт, флопа, терна и ривера. Повторный клик по занятой карте или по слоту убирает ее.
- Быстрый текстовый ввод понимает пробелы и слитные пары без учета регистра, с разделителем `|` или без него; для десятки работают и `10`, и `T`: `As Kh | 10d Js Qh`, `as10h tdjsqh`, `As10h`, `AsKh`. Подтверждение через Enter или `OK`.
- Горячие клавиши внутри окна: `/` переводит фокус в строку ввода карт, `Backspace` (вне текстовых полей) убирает последнюю карту от ривера к первой карманной, а `Esc` или `Ctrl+R` сохраняет текущую раздачу в историю (если заданы обе карманные карты) и очищает стол.
- Быстрые кнопки банка (`+100`, `+500`, `+1K`, `+5K`, сброс `0`) и доли банка для колла (`1/3`, `1/2`, `2/3`, `Pot`, `2x`).
- Сворачиваемая история последних 25 раздач в памяти (карты, эквити, банк/колл, EV и подсказка). Клик по строке возвращает раздачу на стол, кнопка `Очистить` удаляет список.
- Автоматическая загрузка системных шрифтов Windows с поддержкой кириллицы (`segoeui.ttf`, резерв `arial.ttf` и `seguisym.ttf`).

## Сборка и тесты

Требуется Rust (проверено на 1.100.1, `x86_64-pc-windows-gnu`).

```bash
cargo test
cargo build --release
```

Готовый файл появляется в `target/release/holdem-hud.exe`.

## Лицензия

MIT, 2026 Elliot Alderson.
