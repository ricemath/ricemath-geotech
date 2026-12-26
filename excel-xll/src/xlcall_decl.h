/* The part of the Excel C API (XLOPER12) that this add-in uses. Written from the public description of the API. */
#ifndef XLCALL_DECL_H
#define XLCALL_DECL_H

#include <stdint.h>

#define xltypeNum 0x0001
#define xltypeStr 0x0002
#define xltypeBool 0x0004
#define xltypeRef 0x0008
#define xltypeErr 0x0010
#define xltypeFlow 0x0020
#define xltypeMulti 0x0040
#define xltypeMissing 0x0080
#define xltypeNil 0x0100
#define xltypeSRef 0x0400
#define xltypeInt 0x0800
#define xlbitXLFree 0x1000
#define xlbitDLLFree 0x4000
#define xlerrValue 15
#define xlerrNum 36
#define xlerrNA 42
#define xlfRegister 149
#define xlGetName 9
#define xlFree 16384
#define xlfRegisterBit 0

typedef struct xloper12 {
    union {
        double num;
        uint16_t *str;
        int32_t xbool;
        int32_t err;
        int32_t w;
        struct {
            struct xloper12 *lparray;
            int32_t rows;
            int32_t columns;
        } array;
        unsigned char pad_[24]; /* the size of the union in the Excel header (x64) */
    } val;
    uint32_t xltype;
} XLOPER12;

typedef XLOPER12 *LPXLOPER12;

#endif
