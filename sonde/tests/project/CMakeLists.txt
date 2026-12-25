# A project that adds sonde with add_subdirectory (REQ_SONDE_BUILD), with its own
# tinycbor, without the hosted parts and with smaller bounds. The test of sonde
# a_project_adds_sonde_with_add_subdirectory builds it and runs its test.
cmake_minimum_required(VERSION 3.16)

project(sonde_project LANGUAGES C CXX)

# the tinycbor of the project, from the sources the build of sonde fetched
set(BUILD_TOOLS OFF CACHE BOOL "")
add_subdirectory(${TINYCBOR_SOURCE_DIR} tinycbor EXCLUDE_FROM_ALL)
target_compile_definitions(tinycbor INTERFACE PROJECT_TINYCBOR)

set(SONDE_FETCH_TINYCBOR OFF CACHE BOOL "")
set(SONDE_HOSTED OFF CACHE BOOL "")
# plain variables, which go before the defaults of sonde
set(SONDE_LOGF_MAX 16)
set(SONDE_PATH_MAX 8)
add_subdirectory(${SONDE_SOURCE_DIR} sonde)
if(TARGET sonde_tests OR TARGET sonde_example_bare_metal)
    message(FATAL_ERROR "sonde builds its tests or examples in a project that adds it")
endif()

add_executable(app app.cpp)
# below the C++17 that sonde::sonde requires
set_target_properties(app PROPERTIES CXX_STANDARD 14)
target_link_libraries(app PRIVATE sonde::sonde)

enable_testing()
add_test(NAME app COMMAND app)
