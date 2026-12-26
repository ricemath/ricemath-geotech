/* The Excel side of the add-in: conversion of XLOPER12 values and the exports. */
#ifndef XLL_XLL_H
#define XLL_XLL_H

#include "rt.h"
#include "xlcall_decl.h"

#if defined(_WIN32)
#define XLL_EXPORT __declspec(dllexport)
#else
#define XLL_EXPORT __attribute__((visibility("default")))
#endif

typedef struct {
    const char *name;
    void *fn;
} xl_export;

extern const xl_export xl_exports[];

XLL_EXPORT void xlAutoFree12(LPXLOPER12 x);
LPXLOPER12 xl_call(int index, LPXLOPER12 *args, int n);
/* The text of the argument types of the function `index`: `Q` for the result and each argument. */
void xl_type_text(int index, char *buf, size_t cap);

#endif
