# rusmorph для Python, Ruby и WebAssembly

Библиотека для морфологического анализа русского языка. Находит начальные формы слов, склоняет слова и ФИО по падежам, согласует слова с числами и предлагает исправления опечаток. Словари и правила встроены в пакет.

Примеры и справочник API для [Python](python/README.md), [Ruby](ruby/README.md) и [WebAssembly](wasm/README.md).

## Установка

### Python из [PyPI](https://pypi.org/project/rusmorph/)

Требуется Python 3.10 или новее.

```sh
python -m pip install rusmorph
```

### Ruby из [RubyGems](https://rubygems.org/gems/rusmorph)

Требуется RubyGems 3.4.22 или новее.

```sh
gem install rusmorph
```

| Система | Python | Ruby |
| --- | --- | --- |
| macOS 11+ | arm64 | 2.6+, arm64 и x86_64 |
| Linux с glibc 2.34+ | arm64 и x86_64 | 2.6+, arm64 и x86_64 |
| Windows x64 | x86_64 | RubyInstaller 3.1+, x64 UCRT |

Установщик выбирает архив для вашей платформы. В него уже входит скомпилированная библиотека. Скачать архивы версии 0.1.1 и посмотреть инструкции по локальной установке можно в папках [Python](packages/0.1.1/python/) и [Ruby](packages/0.1.1/ruby/).

## Быстрый старт

Создайте анализатор и используйте его для последующих вызовов.

### Python

```python
import rusmorph

morph = rusmorph.analyzer()  # Создаём анализатор со встроенными словарями
print(", ".join(morph.normal_forms("друзья")))  # Находим начальные формы

book = morph.inflect_word("книга")  # Склоняем слово по падежам
genitive = book.singular[0].forms.genitive
if genitive is not None:
    print(f"без {genitive}")

fio = morph.inflect_fio("Иванова Мария Петровна")  # Склоняем ФИО
print(fio.forms.dative.value)

word = "яблллоко"
# Предлагаем исправления, если слова нет в словаре
if not morph.word_is_known(word):
    print(", ".join(morph.suggest(word)))

# Согласуем слово «год» с числом 5
form = morph.parse("год")[0].make_agree_with_number(5)
if form is not None:
    print(f"5 {form.word()}")
```

### Ruby

```ruby
require "rusmorph"

morph = Rusmorph.analyzer  # Создаём анализатор со встроенными словарями
puts morph.normal_forms("друзья").join(", ")  # Находим начальные формы

book = morph.inflect_word("книга")  # Склоняем слово по падежам
genitive = book.singular.first.forms.genitive
puts "без #{genitive}" if genitive

fio = morph.inflect_fio("Иванова Мария Петровна")  # Склоняем ФИО
puts fio.forms.dative.value

word = "яблллоко"
# Предлагаем исправления, если слова нет в словаре
puts morph.suggest(word).join(", ") unless morph.word_is_known(word)

# Согласуем слово «год» с числом 5
form = morph.parse("год").first.make_agree_with_number(5)
puts "5 #{form.word}" if form
```

### WebAssembly в браузере

В проекте на Vite скопируйте `rusmorph.js` и `rusmorph_bg.wasm` из [сборки 0.1.1](packages/0.1.1/wasm/) в `src/wasm/`. При сборке Vite включит WASM-файл в приложение. Сервер должен отдавать его с типом `application/wasm`.

В `src/morph.js` один раз инициализируйте анализатор.

```js
import init, { analyzer } from "./wasm/rusmorph.js";

await init(); // Загружает rusmorph_bg.wasm рядом с rusmorph.js
export const morph = analyzer();
```

В точке входа приложения `src/main.js` импортируйте готовый анализатор.

```js
import { morph } from "./morph.js";

console.log(morph.normalForms("друзья").join(", ")); // Начальные формы слова

const book = morph.inflectWord("книга"); // Склоняем слово по падежам
const genitive = book.singular[0]?.forms.genitive;
if (genitive) console.log(`без ${genitive}`);

const fio = morph.inflectFio("Иванова Мария Петровна"); // Склоняем ФИО
console.log(fio.forms.dative.value);

const word = "яблллоко";
if (!morph.wordIsKnown(word)) {
  console.log(morph.suggest(word).join(", ")); // Предлагаем исправления
}

const year = morph.agreeWithNumber("год", 5)[0]; // Согласуем слово с числом
if (year) console.log(`5 ${year}`);
```

Используйте тот же `morph` для последующих запросов. Когда анализатор больше не нужен, вызовите `morph.free()`. Настройка TypeScript и остальные методы описаны в [руководстве по WebAssembly](wasm/README.md).

Все три примера выводят один и тот же результат.

```text
друг
без книги
Ивановой Марии Петровне
яблоко
5 лет
```

## API для Python и Ruby

### Разбор слова

Метод `parse` принимает одно слово и возвращает возможные разборы. Например, «книгами» — форма существительного «книга» в творительном падеже множественного числа. У каждого разбора `normal_form` возвращает начальную форму, а `tag` — грамматические признаки. Чтобы получить только начальные формы, вызовите `normal_forms`.

### Склонение слова

Метод `inflect_word` принимает слово в любом падеже и возвращает `WordForms`. В поле `singular` находятся варианты склонения в единственном числе, в `plural` — во множественном. Эти списки формируются независимо.

У каждого варианта `normal_form` хранит начальную форму, а `forms` — формы шести основных падежей. Например, для слова «чай» родительный падеж единственного числа — «чая». Если нужной формы нет, значение поля — `None` в Python и `nil` в Ruby.

### Склонение ФИО

Метод `inflect_fio` принимает ФИО в именительном падеже и возвращает формы всех шести падежей, сохраняя порядок частей и регистр. Для одного падежа вызовите `parse_fio`, затем `inflect`.

Если пол известен, укажите его с помощью `with_gender`. Например, «Женя Бондарчук» в родительном падеже — «Жени Бондарчука» для мужчины и «Жени Бондарчук» для женщины. Если фамилия, имя и отчество хранятся в отдельных полях, передайте их через `FioInput.parts`.

### Исправление опечаток

Метод `suggest` подбирает словарные варианты исправления для одного слова. Первыми идут варианты с меньшим числом правок. Выбор зависит от смысла фразы. Например, для «яблко» подходят и «яблок» («корзина яблок»), и «яблоко» («спелое яблоко»).

В `suggest_with_options` параметр `max_distance` задаёт число допустимых правок (от 0 до 3), а `limit` — максимальное число вариантов.

### Ввод и ошибки

За один вызов анализатор обрабатывает одно слово или одно ФИО. Длина измеряется в кодовых точках Unicode.

- Слово может содержать от 1 до 256 символов. Пробелы и управляющие символы недопустимы.
- ФИО может состоять из одной, двух или трёх частей общей длиной до 300 символов с учётом пробелов.

При ошибке анализа возникает `rusmorph.Error` в Python или `Rusmorph::Error` в Ruby. Поле `kind` содержит код ошибки, поле `reason` уточняет причину ограничения.

| Ввод | `kind` | `reason` |
| --- | --- | --- |
| Пустая строка | `Empty` | `None` в Python, `nil` в Ruby |
| Два слова вместо одного или ФИО длиннее 300 символов | `InvalidInput` | `None` в Python, `nil` в Ruby |
| Слово длиннее 256 символов | `Limit` | `WordTooLong` |

При ошибке загрузки встроенных словарей возникает `InitializationError`.

## Словари и лицензии

Лицензия MIT распространяется на код rusmorph, код пакетов для Python, Ruby и WebAssembly и правила склонения ФИО проекта «Петрович».

- Словарь словоформ (`ru.dict`) и список приставок распространяются по CC BY-SA 3.0.
- База имён, фамилий и отчеств (`ru-names.dict`) распространяется по CC BY-SA 4.0.

Лицензионные уведомления и ссылки на условия использования собраны в `LICENSES.txt` каждого пакета. [Лицензия MIT](LICENSE-MIT) · [Источники словарей и правил](https://docs.rs/crate/rusmorph/0.1.1/source/NOTICE.md).

## Сборка из исходников

Для WebAssembly см. [инструкцию по сборке модуля](wasm/README.md#сборка).

### Python и Ruby

Требуется Rust 1.88 или новее. Для сборки на Windows x64 с MSVC сначала включите статическую компоновку среды выполнения в PowerShell.

```powershell
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = "-C target-feature=+crt-static"
```

В корне репозитория выполните команду сборки.

```sh
cargo build --release --locked
```

Чтобы проверить сборку, выполните в корне репозитория команду для своего языка.

**Python** (на Windows замените `python3` на `python`)

```sh
python3 -S -c "from python.rusmorph import analyzer; analyzer(); print('OK')"
```

**Ruby**

```sh
ruby -r ./ruby/lib/rusmorph -e "Rusmorph.analyzer; puts 'OK'"
```

При успешной загрузке анализатора в терминале появится `OK`.
