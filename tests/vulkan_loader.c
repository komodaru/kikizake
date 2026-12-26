/* Native loader bootstrap ABI from the pinned Khronos vk_platform.h and vulkan_core.h.
 * System loader only. Extension advertisement is not a Win32 surface call. */

#ifndef _WIN32_WINNT
#define _WIN32_WINNT 0x0602
#endif
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

enum { MAX_EXTENSION_NAME = 256, MAX_EXTENSIONS = 256 };
typedef struct VkInstance_T *Instance;
typedef int32_t Result;
typedef void (WINAPI *VoidFunction)(void);
typedef VoidFunction (WINAPI *InstanceProc)(Instance, const char *);
typedef struct {
    char name[MAX_EXTENSION_NAME];
    uint32_t version;
} Extension;
typedef Result (WINAPI *EnumerateExtensions)(const char *, uint32_t *, Extension *);

_Static_assert(sizeof(Extension) == 260 && offsetof(Extension, version) == 256, "VkExtensionProperties ABI");
_Static_assert(sizeof(FARPROC) == sizeof(InstanceProc), "loader symbol ABI");
_Static_assert(sizeof(VoidFunction) == sizeof(EnumerateExtensions), "Vulkan function pointer ABI");

static void enumerate(EnumerateExtensions call) {
    uint32_t count = 0;
    Result result = call(NULL, &count, NULL);
    printf("observed vkEnumerateInstanceExtensionProperties count %d %u\n", (int)result, (unsigned)count);
    if (result != 0 || count > MAX_EXTENSIONS) {
        puts("unavailable extension-list");
        return;
    }

    static Extension extensions[MAX_EXTENSIONS];
    uint32_t written = count;
    result = call(NULL, &written, extensions);
    printf("observed vkEnumerateInstanceExtensionProperties list %d %u\n", (int)result, (unsigned)written);
    if (result != 0 || written > count) {
        puts("unavailable extension-list");
        return;
    }
    int advertised = 0;
    const char target[] = "VK_KHR_win32_surface";
    for (uint32_t i = 0; i < written; i++)
        if (memcmp(extensions[i].name, target, sizeof target) == 0)
            advertised = 1;
    printf("advertised VK_KHR_win32_surface %d\n", advertised);
}

int main(void) {
    printf("kikizake vulkan-loader %u\n", (unsigned)(8 * sizeof(void *)));
    HMODULE loader = LoadLibraryExW(L"vulkan-1.dll", NULL, LOAD_LIBRARY_SEARCH_SYSTEM32);
    if (!loader) {
        printf("unavailable loader %lu\ndone\n", (unsigned long)GetLastError());
        return 0;
    }

    FARPROC symbol = GetProcAddress(loader, "vkGetInstanceProcAddr");
    if (!symbol) {
        puts("unavailable resolver");
    } else {
        InstanceProc resolve;
        memcpy(&resolve, &symbol, sizeof resolve);
        VoidFunction entry = resolve(NULL, "vkEnumerateInstanceExtensionProperties");
        printf("observed vkGetInstanceProcAddr %d\n", entry != NULL);
        if (entry) {
            EnumerateExtensions call;
            memcpy(&call, &entry, sizeof call);
            enumerate(call);
        } else {
            puts("unavailable enumerator");
        }
    }
    FreeLibrary(loader);
    puts("done");
    return 0;
}
