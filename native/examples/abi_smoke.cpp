#include "lumenion.h"
#include <cstdlib>
int main() {
    return lumenion_abi_version() == 1u ? EXIT_SUCCESS : EXIT_FAILURE;
}
