# rusmorph 0.1.0 для Ruby

RubyGems 3.4.22+. На macOS и Linux требуется Ruby 2.6+, на Windows x64 — RubyInstaller 3.1+ (UCRT).

## Установка из RubyGems

```sh
gem install rusmorph -v 0.1.0
```

## Установка из локального архива

В папке со скачанным архивом выполните команду для своей платформы. Для установки без сети зависимость `fiddle` версии 1.0 или новее должна быть установлена или доступна в этой же папке в виде gem-файла.

**macOS (Apple Silicon и Intel)**

```sh
gem install --local ./rusmorph-0.1.0-universal-darwin.gem
```

**Linux arm64 (glibc 2.34+)**

```sh
gem install --local ./rusmorph-0.1.0-aarch64-linux-gnu.gem
```

**Linux x86_64 (glibc 2.34+)**

```sh
gem install --local ./rusmorph-0.1.0-x86_64-linux-gnu.gem
```

**Windows x64 (RubyInstaller UCRT)**

```sh
gem install --local ./rusmorph-0.1.0-x64-mingw-ucrt.gem
```
