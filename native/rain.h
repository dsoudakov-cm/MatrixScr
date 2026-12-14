#pragma once
#include <stdint.h>
void *rain_new(void);
void rain_free(void *);
uint32_t rain_preset(uint32_t id);
void rain_frame(void *, uint32_t *pixels, uint32_t width, uint32_t height, uint32_t options);
