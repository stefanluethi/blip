# Catch2 must be built with the standard of the tests, or its library lacks the
# printer of std::string_view (MSVC defaults to C++14)
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

include(FetchContent)
FetchContent_Declare(Catch2
    URL https://github.com/catchorg/Catch2/archive/refs/tags/v3.9.1.tar.gz
    URL_HASH SHA256=a215c2a723bd7483efd236dc86066842a389cb4e344c61119c978acdf24d39be
)
FetchContent_MakeAvailable(Catch2)

find_package(Threads REQUIRED)

add_executable(sonde_tests
    test_batches.cpp
    test_encoding.cpp
    test_file_sink.cpp
    test_hello.cpp
    test_threads.cpp
    test_tracer.cpp
)
target_link_libraries(sonde_tests PRIVATE sonde::sonde Catch2::Catch2WithMain Threads::Threads)
target_compile_definitions(sonde_tests PRIVATE
    SONDE_TEST_DATA="${CMAKE_CURRENT_SOURCE_DIR}/data"
    SONDE_CMAKE_VERSION="${sonde_VERSION}"
)
if(MSVC)
    target_compile_options(sonde_tests PRIVATE /W4 /permissive- /utf-8)
    target_compile_definitions(sonde_tests PRIVATE _CRT_SECURE_NO_WARNINGS)
else()
    target_compile_options(sonde_tests PRIVATE -Wall -Wextra -Wpedantic)
endif()

list(APPEND CMAKE_MODULE_PATH ${catch2_SOURCE_DIR}/extras)
include(Catch)
catch_discover_tests(sonde_tests WORKING_DIRECTORY ${CMAKE_CURRENT_BINARY_DIR})

# REQ_SONDE_BUILD: a project that adds sonde, built and tested at test time; it takes the
# sources of tinycbor fetched above, as its own
FetchContent_GetProperties(tinycbor)
add_test(NAME a_project_adds_sonde_with_add_subdirectory
    COMMAND ${CMAKE_CTEST_COMMAND} --build-and-test
        ${CMAKE_CURRENT_SOURCE_DIR}/project ${CMAKE_CURRENT_BINARY_DIR}/project
        --build-generator ${CMAKE_GENERATOR}
        --build-config $<CONFIG>
        --build-options -DCMAKE_BUILD_TYPE=$<CONFIG>
            -DCMAKE_C_COMPILER=${CMAKE_C_COMPILER} -DCMAKE_CXX_COMPILER=${CMAKE_CXX_COMPILER}
            -DSONDE_SOURCE_DIR=${PROJECT_SOURCE_DIR} -DTINYCBOR_SOURCE_DIR=${tinycbor_SOURCE_DIR}
        --test-command ${CMAKE_CTEST_COMMAND} --build-config $<CONFIG> --output-on-failure
)
