// C++17 / Win32。可在 MSVC x64 开发者命令提示符中编译：
// cl /utf-8 /std:c++17 /O2 /W4 /MT Sync-ThemeWallpaper.cpp /Fe:Sync-ThemeWallpaper-CPP.exe /link /SUBSYSTEM:WINDOWS advapi32.lib user32.lib shell32.lib
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <shellapi.h>
#include <wchar.h>

namespace {
constexpr auto themeKey = LR"(Software\Microsoft\Windows\CurrentVersion\Themes\Personalize)";
// 三个版本共用单实例锁，避免多个程序同时换图。
constexpr auto instanceName = LR"(Local\ThemeWallpaperSync.Rust.11D98437)";
constexpr DWORD retryMs = 10'000;

// 每个对象独占一份系统资源，离开作用域时按逆序释放。
template<class T, auto release>
class Resource {
    T value;
public:
    explicit Resource(T raw) noexcept : value(raw) {}
    ~Resource() { if (value) release(value); }
    Resource(const Resource&) = delete;
    Resource& operator=(const Resource&) = delete;
    T get() const noexcept { return value; }
    explicit operator bool() const noexcept { return value != nullptr; }
};
using Handle = Resource<HANDLE, CloseHandle>;
using Key = Resource<HKEY, RegCloseKey>;
using Arguments = Resource<wchar_t**, LocalFree>;

enum class Mode { unknown, dark, light };

Mode readMode(HKEY key) {
    DWORD value = 0, size = sizeof(value);
    const auto status = RegGetValueW(key, nullptr, L"SystemUsesLightTheme",
                                    RRF_RT_REG_DWORD, nullptr, &value, &size);
    if (status != ERROR_SUCCESS || value > 1) return Mode::unknown;
    return value ? Mode::light : Mode::dark;
}

struct Wallpapers {
    wchar_t* light;
    wchar_t* dark;

    bool parse(int count, wchar_t** args) {
        for (int i = 1; i < count; i += 2) {
            if (i + 1 >= count) return false;
            auto* path = args[i + 1];
            const bool drive = path[0] && path[1] == L':' &&
                               (path[2] == L'\\' || path[2] == L'/');
            const bool unc = path[0] == L'\\' && path[1] == L'\\';
            if (!drive && !unc) return false;
            if (_wcsicmp(args[i], L"-LightWallpaper") == 0) light = path;
            else if (_wcsicmp(args[i], L"-DarkWallpaper") == 0) dark = path;
            else return false;
        }
        return true;
    }

    bool apply(Mode mode) const {
        auto* path = mode == Mode::light ? light : dark;
        const DWORD attr = GetFileAttributesW(path);
        if (attr == INVALID_FILE_ATTRIBUTES || (attr & FILE_ATTRIBUTE_DIRECTORY))
            return false;
        return SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, path,
                                     SPIF_UPDATEINIFILE | SPIF_SENDCHANGE) != FALSE;
    }
};

void watch(const Wallpapers& files) {
    Handle changed{CreateEventW(nullptr, FALSE, FALSE, nullptr)};
    if (!changed) return;
    HKEY raw = nullptr;
    if (RegOpenKeyExW(HKEY_CURRENT_USER, themeKey, 0, KEY_QUERY_VALUE | KEY_NOTIFY,
                      &raw) != ERROR_SUCCESS) return;
    Key key{raw};
    Mode last = Mode::unknown;
    // 通知是一次性的。先注册再同步，避免遗漏换图期间的变化。
    while (RegNotifyChangeKeyValue(key.get(), FALSE, REG_NOTIFY_CHANGE_LAST_SET,
                                   changed.get(), TRUE) == ERROR_SUCCESS) {
        for (;;) {
            const Mode mode = readMode(key.get());
            if (mode != Mode::unknown && mode != last && files.apply(mode))
                last = mode;

            // 正常时无限等待。仅在读取或换图失败后定时重试。
            const bool synced = mode != Mode::unknown && mode == last;
            const DWORD result = WaitForSingleObject(changed.get(), synced ? INFINITE : retryMs);
            if (result == WAIT_OBJECT_0) break;
            if (result != WAIT_TIMEOUT) return;
        }
    }
}
} // namespace

int WINAPI WinMain(HINSTANCE, HINSTANCE, LPSTR, int) {
    wchar_t windows[MAX_PATH], light[MAX_PATH + 64], dark[MAX_PATH + 64];
    const UINT len = GetWindowsDirectoryW(windows, MAX_PATH);
    if (!len || len >= MAX_PATH) return 1;
    swprintf(light, MAX_PATH + 64, LR"(%ls\Web\Wallpaper\Windows\img0.jpg)", windows);
    swprintf(dark, MAX_PATH + 64, LR"(%ls\Web\Wallpaper\Windows\img19.jpg)", windows);
    Wallpapers files{light, dark};
    int argc = 0;
    Arguments args{CommandLineToArgvW(GetCommandLineW(), &argc)};
    if (!args || !files.parse(argc, args.get())) return 2;
    Handle instance{CreateMutexW(nullptr, FALSE, instanceName)};
    if (!instance) return 1;
    if (GetLastError() == ERROR_ALREADY_EXISTS) return 0;
    for (;;) {
        watch(files);
        Sleep(retryMs);  // 监听失效后重新打开注册表项。
    }
}
