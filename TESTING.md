# Проверка Pulse 1.0.0

## Выполнено локально

- Три теста Rust проверяют границы значений, обработку недоступных датчиков, нулевую нагрузку и пересчёт объёма памяти.
- Три набора тестовых показаний C# проверяют GPU Core, D3D, раздельную обработку общей и выделенной памяти, температуру ядра и отсутствие полной информации.
- На Windows x64 тестовая сборка того же сценария Inno Setup установила файлы во временный каталог. SHA-256 каждого файла совпал с исходным пакетом. При этом на компьютере уже был установлен PawnIO.
- Проверены запуск основного интерфейса и показания для Ryzen 7 H 255 и NVIDIA RTX 5050 Laptop. Дополнительный запуск с --no-cpu --lhm вернул данные NVIDIA через резервный модуль без запроса повышения прав.
- При проверке импортов Pulse.exe не обнаружено зависимости от VCRUNTIME140.dll. Подтверждена сборка в режиме -Offline с заполненным локальным кэшем.

## Повторяемая проверка упаковки

В PowerShell 7 на Windows запусти из корня проекта:

~~~powershell
./build.ps1 -Smoke
$dir = Join-Path $env:TEMP ("Pulse-test-" + [guid]::NewGuid())
$argsList = '/CURRENTUSER /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /TASKS="" /DIR="' + $dir + '"'
$proc = Start-Process ./dist/Pulse-smoke.exe -ArgumentList $argsList -Wait -PassThru -WindowStyle Hidden
if ($proc.ExitCode -ne 0) {throw "Setup failed"}
Get-ChildItem stage -Recurse -File | ForEach-Object {
    $relative = [IO.Path]::GetRelativePath((Resolve-Path stage).Path, $_.FullName)
    $target = Join-Path $dir $relative
    if ((Get-FileHash $_.FullName).Hash -ne (Get-FileHash $target).Hash) {throw $relative}
}
~~~

Тестовая версия допускает установку без повышения прав, не регистрирует удаление и не создаёт ярлыки. Для релиза используется только Pulse-1.0.0-Windows-x64-Setup.exe.

## Перед открытым релизом

- [ ] На чистой Windows 10 и 11 x64 с отключённой сетью проверить обычный установщик в Program Files и запуск встроенного мастера PawnIO. Проверить отказ и повторную установку.
- [ ] Проверить удаление Pulse и сохранность общего драйвера.
- [ ] На Intel CPU, Intel Arc, Intel iGPU и AMD Radeon сверить реальные показания со штатными утилитами.
- [ ] Проверить сочетание клавиш, прозрачность, смену монитора и сохранение настроек поверх игры без рамки.
- [ ] Проверить предупреждения SmartScreen и решить вопрос подписи до публичного распространения.
