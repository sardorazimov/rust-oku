#include <iostream>
#include <memory>

struct FileLike {
    FileLike() {
        std::cout << "kaynak alindi\n";
    }

    ~FileLike() {
        std::cout << "kaynak birakildi\n";
    }
};

int main() {
    auto resource = std::make_unique<FileLike>();
    std::cout << "is yapiliyor\n";
}

