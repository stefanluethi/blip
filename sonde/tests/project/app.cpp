// The application of the project: fails to build or returns 1 if sonde is not built as
// the project configured it.

// before sonde.hpp, which needs C++17 itself
#ifdef _MSVC_LANG
static_assert(_MSVC_LANG >= 201703L, "sonde::sonde raises the standard to C++17");
#else
static_assert(__cplusplus >= 201703L, "sonde::sonde raises the standard to C++17");
#endif

#include <sonde/sonde.hpp>

#include <cstdio>
#include <string>

#ifndef PROJECT_TINYCBOR
#error "sonde links a tinycbor other than the one of the project"
#endif

static_assert(sonde::default_clock() == nullptr, "a build without SONDE_HOSTED has no clock");

namespace {

/// The bytes a queue sends for `trace`.
template <typename F>
std::string traced(F trace) {
    sonde::Storage<256, 1> storage;
    sonde::Queue queue{storage};
    trace(queue);
    queue.commit();
    const sonde::Batch batch = queue.take();
    return std::string(reinterpret_cast<const char*>(batch.data), batch.size);
}

}  // namespace

int main() {
    // SONDE_LOGF_MAX=16 keeps 15 bytes and the NUL
    const bool logf_cut = traced([](sonde::Queue& queue) {
        queue.logf(sonde::Level::Info, "%s", "0123456789abcdefghij");
    }) == traced([](sonde::Queue& queue) { queue.log(sonde::Level::Info, "0123456789abcde"); });

    // SONDE_PATH_MAX=8: "ab/cdefg" fits, "ab/cdefgh" does not
    sonde::Storage<256, 1> storage;
    sonde::Queue queue{storage};
    const sonde::Tracer tracer{queue, "ab"};
    const bool path_bounded = tracer.value("cdefg", 1u) == sonde::Status::Ok &&
                              tracer.value("cdefgh", 1u) == sonde::Status::TooLarge;

    std::printf("logf cut at SONDE_LOGF_MAX: %d, path bounded by SONDE_PATH_MAX: %d\n",
                logf_cut, path_bounded);
    return logf_cut && path_bounded ? 0 : 1;
}
