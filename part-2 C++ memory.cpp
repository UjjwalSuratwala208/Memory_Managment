#include <iostream>
#include <memory>
#include <atomic>
using namespace std;

static atomic<long long> allocatedBytes(0);

void* operator new(size_t size) {
    allocatedBytes += (long long)size;
    return malloc(size);
}
void operator delete(void* ptr) noexcept {
    free(ptr);
}

int main() {
    cout << "Allocated bytes (start): " << allocatedBytes.load() << endl;

    // Allocate dynamically using RAII
    auto arr = make_unique<int[]>(1000000);
    arr[0] = 42;

    cout << "Allocated bytes (after allocation): " << allocatedBytes.load() << endl;
    cout << "First element: " << arr[0] << endl;

    // When main ends, unique_ptr frees memory automatically (RAII)
    cout << "Allocated bytes (end, before exit): " << allocatedBytes.load() << endl;
    return 0;
}
