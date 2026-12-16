// 保存为 UTF-8。用 MSVC 的 x64 开发者命令提示符编译：
// cl /utf-8 /O2 /W4 /MT Sync-ThemeWallpaper.c /Fe:Sync-ThemeWallpaper-C.exe /link /SUBSYSTEM:WINDOWS advapi32.lib user32.lib shell32.lib
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <shellapi.h>
#include <wchar.h>

#define THEME_KEY L"Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"
#define RETRY_MS 10000
// 与已部署的 Rust 版共用同一把锁，避免两个版本同时改壁纸。
#define INSTANCE_NAME L"Local\\ThemeWallpaperSync.Rust.11D98437"

typedef struct {
    const wchar_t *light;
    const wchar_t *dark;
} Wallpapers;

// 只读取 Windows 系统模式。0 为深色，1 为浅色，-1 表示读取失败。
static int read_mode(HKEY key)
{
    DWORD value = 0, size = sizeof(value);
    LSTATUS status = RegGetValueW(key, NULL, L"SystemUsesLightTheme",
                                  RRF_RT_REG_DWORD, NULL, &value, &size);
    if (status != ERROR_SUCCESS || value > 1)
        return -1;
    return (int)value;
}

static BOOL set_wallpaper(const wchar_t *path)
{
    DWORD attrs = GetFileAttributesW(path);
    if (attrs == INVALID_FILE_ATTRIBUTES || (attrs & FILE_ATTRIBUTE_DIRECTORY))
        return FALSE;

    return SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, (PVOID)path,
                                 SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);
}

static void watch_theme(HKEY key, HANDLE changed, const Wallpapers *files)
{
    int last_mode = -1;  // 启动时先同步一次。
    for (;;) {
        // 先注册通知，再读取当前值。换图期间发生的变化也会保留下来。
        if (RegNotifyChangeKeyValue(key, FALSE, REG_NOTIFY_CHANGE_LAST_SET,
                                    changed, TRUE) != ERROR_SUCCESS)
            return;

        for (;;) {
            int mode = read_mode(key);
            if (mode >= 0 && mode != last_mode) {
                const wchar_t *path = mode ? files->light : files->dark;
                if (set_wallpaper(path))
                    last_mode = mode;
            }

            // 正常时无限等待。只有读取或换图失败才会在 10 秒后重试。
            DWORD timeout = (mode >= 0 && mode == last_mode) ? INFINITE : RETRY_MS;
            DWORD result = WaitForSingleObject(changed, timeout);
            if (result == WAIT_OBJECT_0)
                break;  // 通知是一次性的，回到外层重新注册。
            if (result != WAIT_TIMEOUT)
                return;
        }
    }
}

static void run(const Wallpapers *files)
{
    for (;;) {
        HKEY key;
        HANDLE changed = CreateEventW(NULL, FALSE, FALSE, NULL);
        if (changed) {
            if (RegOpenKeyExW(HKEY_CURRENT_USER, THEME_KEY, 0,
                              KEY_QUERY_VALUE | KEY_NOTIFY, &key) == ERROR_SUCCESS) {
                watch_theme(key, changed, files);
                RegCloseKey(key);
            }
            CloseHandle(changed);
        }
        Sleep(RETRY_MS);  // 监听失败时重新打开注册表项。
    }
}

// 兼容现有任务的 -LightWallpaper 和 -DarkWallpaper 参数。
static BOOL parse_args(int argc, wchar_t **argv, Wallpapers *files)
{
    for (int i = 1; i < argc; i += 2) {
        if (i + 1 == argc)
            return FALSE;
        const wchar_t *path = argv[i + 1];
        BOOL drive = path[0] && path[1] == L':' && (path[2] == L'\\' || path[2] == L'/');
        BOOL unc = path[0] == L'\\' && path[1] == L'\\';
        if (!drive && !unc)
            return FALSE;
        if (_wcsicmp(argv[i], L"-LightWallpaper") == 0)
            files->light = path;
        else if (_wcsicmp(argv[i], L"-DarkWallpaper") == 0)
            files->dark = path;
        else
            return FALSE;
    }
    return TRUE;
}

// Windows 图形子系统入口，后台运行时不会出现命令行窗口。
int WINAPI WinMain(HINSTANCE instance, HINSTANCE previous, LPSTR args, int show)
{
    (void)instance; (void)previous; (void)args; (void)show;
    wchar_t windows[MAX_PATH], light[MAX_PATH + 64], dark[MAX_PATH + 64];
    UINT len = GetWindowsDirectoryW(windows, MAX_PATH);
    if (!len || len >= MAX_PATH)
        return 1;
    swprintf(light, MAX_PATH + 64, L"%ls\\Web\\Wallpaper\\Windows\\img0.jpg", windows);
    swprintf(dark, MAX_PATH + 64, L"%ls\\Web\\Wallpaper\\Windows\\img19.jpg", windows);
    Wallpapers files = { light, dark };

    int argc;
    wchar_t **argv = CommandLineToArgvW(GetCommandLineW(), &argc);
    if (!argv || !parse_args(argc, argv, &files)) {
        LocalFree(argv);
        return 2;
    }

    HANDLE mutex = CreateMutexW(NULL, FALSE, INSTANCE_NAME);
    if (!mutex) {
        LocalFree(argv);
        return 1;
    }
    if (GetLastError() != ERROR_ALREADY_EXISTS)
        run(&files);

    CloseHandle(mutex);
    LocalFree(argv);
    return 0;
}
