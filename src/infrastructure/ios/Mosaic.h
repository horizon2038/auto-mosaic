#pragma once
#include <stddef.h>
#include <stdint.h>

typedef struct { uint8_t *data; size_t len; } MosaicBuffer;

void mosaic_init(void);
MosaicBuffer mosaic_open(const uint8_t *data, size_t len);
MosaicBuffer mosaic_edit(int32_t action, float x, float y, float u, float v);
MosaicBuffer mosaic_export(void);
int32_t mosaic_status(void);
void mosaic_free(MosaicBuffer buffer);
