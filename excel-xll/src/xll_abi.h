/* Own interface declarations; 64-bit Windows only. No SDK header is used.
 * XLOPER12's largest union member occupies 24 bytes (reference/flow storage).
 * The 4-byte type follows at offset 24; 8-byte alignment rounds size to 32.
 * External reference text was not read in this offline implementation. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#if !defined(_WIN64)
#error "The XLL requires 64-bit Windows"
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
_Static_assert(sizeof(void *) == 8, "64-bit pointers required");
_Static_assert(sizeof(XCHAR) == 2, "Excel UTF-16 code unit");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64, xltypeInt = 2048,
       xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0, xlSpecial = 0x4000,
       xlFree = xlSpecial, xlCoerce = xlSpecial | 2, xlGetName = xlSpecial | 9, xlfRegister = 149 };
#endif
