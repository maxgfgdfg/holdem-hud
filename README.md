# holdem-hud

A standalone Texas Hold'em overlay calculator written in Rust with `eframe` and `egui`. It runs as a translucent always-on-top desktop window where you enter cards, pot size, call amount, and opponent count by hand.

It does not read game memory, inject into any process, capture the screen, or send input to another window. All math runs locally from the cards you pick or type.

## What it calculates

- Exact 5-of-7 hand evaluation (High Card through Royal Flush, including the A-2-3-4-5 wheel) with packed `u32` tie-breaking scores.
- Monte Carlo equity simulation (`XorShift64`, 20,000 iterations by default, 1 to 8 opponents) returning win, tie, lose, and total equity percentages.
- Pre-flop starting hand tier (`Premium`, `Strong`, `Playable`, `Marginal`, `Weak`).
- Exact flop and turn outs scanner counting unseen cards that raise your hand category, with exact 1-card and 2-card hit probabilities.
- Pot odds, required equity, call EV, and a quick action cue (`RAISE / VALUE`, `CALL (+EV)`, `BORDERLINE`, `FOLD (-EV)`).

Note on EV math: `pot` means the current pot on the table including the opponent's bet. Pot odds are `call / (pot + call)`, and call EV is `equity * (pot + call) - call` (equivalently `equity * pot - (1 - equity) * call`), so EV reaches `0.00` right at the break-even equity.

## Interface

- Frameless dark window with a draggable title bar, always-on-top toggle, opacity slider (`50%` to `100%`), compact mode toggle, minimize, close, and `RU / EN` language switch (starts in Russian).
- 1-click 52-card grid for Hole 1, Hole 2, Flop 1-3, Turn, and River. Clicking a filled slot or an already placed card clears it.
- Quick text input such as `As Kh | Td Js Qh` (press Enter or click `OK`).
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
- Категорию стартовой руки на префлопе (`Премиум`, `Сильная`, `Играбельная`, `Пограничная`, `Слабая`).
- Точный подсчет аутов на флопе и терне по всем оставшимся в колоде картам, которые улучшают категорию комбинации, с точными вероятностями попадания на следующей карте и до ривера.
- Шансы банка, необходимое эквити, матожидание колла (EV) и подсказку по действию (`РЕЙЗ / ВЭЛЬЮ`, `КОЛЛ (+EV)`, `ПОГРАНИЧНО`, `ФОЛД (-EV)`).

Про формулу EV: в поле банка указывается текущий пот с учетом ставки соперника. Шансы банка считаются как `call / (pot + call)`, а EV колла как `equity * (pot + call) - call` (то же самое, что `equity * pot - (1 - equity) * call`). При эквити, равном шансам банка, EV строго равно нулю.

## Интерфейс

- Безрамочное темное окно с перетаскиванием за верхнюю панель, закреплением поверх окон, ползунком прозрачности (`50%`–`100%`), компактным режимом, кнопками сворачивания и закрытия, а также переключателем `RU / EN` (по умолчанию `RU`).
- Матрица 52 карт в один клик для карманных карт, флопа, терна и ривера. Повторный клик по занятой карте или по слоту убирает ее.
- Поле быстрого текстового ввода формата `As Kh | Td Js Qh` (подтверждение через Enter или `OK`).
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
