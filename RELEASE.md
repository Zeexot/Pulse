Первый публичный выпуск Pulse для Windows x64. Приложение показывает температуру и загрузку CPU и GPU, использование оперативной и видеопамяти. Нажми **Ctrl + Shift + F10**, чтобы переключиться между графиками и компактной панелью поверх игры.

### Какой установщик скачать

Достаточно одного файла. Оба варианта устанавливают одну и ту же версию Pulse.

| Вариант | Когда выбрать |
| --- | --- |
| [**Setup**](https://github.com/Zeexot/Pulse/releases/download/v1.0.1/Pulse-1.0.1-Windows-x64-Setup.exe) · 8,6 МиБ | Для первой установки. В комплекте официальный мастер PawnIO 2.2.0. Установка системного драйвера требует подтверждения. |
| [**NoBundledDriver**](https://github.com/Zeexot/Pulse/releases/download/v1.0.1/Pulse-1.0.1-Windows-x64-NoBundledDriver.exe) · 5,7 МиБ | Если PawnIO уже установлен или ты хочешь обойтись без установки драйвера. Без него некоторые датчики могут быть недоступны. |

**Требования** — Windows 10 версии 2004 или новее либо Windows 11 x64, .NET Framework 4.8 и установленный видеодрайвер с OpenGL. Для части показаний нужны права администратора. Перед обновлением закрой Pulse. Для игр рекомендуется оконный режим без рамки.

**Совместимость** проверена на AMD Ryzen 7 H 255 и NVIDIA RTX 5050 Laptop. Поддержка Intel и Radeon экспериментальная. Прочерк означает, что датчик не вернул данные.

Установщики Pulse пока без цифровой подписи. Для проверки скачанного файла сравни результат команды PowerShell с [SHA256SUMS.txt](https://github.com/Zeexot/Pulse/releases/download/v1.0.1/SHA256SUMS.txt).

~~~powershell
Get-FileHash .\Pulse-1.0.1-Windows-x64-*.exe -Algorithm SHA256
~~~

[Инструкция](https://github.com/Zeexot/Pulse#readme) · [Сборка GitHub Actions](https://github.com/Zeexot/Pulse/actions/runs/52979654615) · [Code signing policy](https://github.com/Zeexot/Pulse/blob/main/CODE_SIGNING.md)
