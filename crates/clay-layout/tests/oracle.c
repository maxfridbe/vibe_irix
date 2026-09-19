// Geometry oracle only. Never linked into the Rust application.
#include <stdio.h>
#include <stdlib.h>
#define CLAY_IMPLEMENTATION
#include "../../../vendor/clay/clay.h"

int main(void) {
    uint32_t capacity = Clay_MinMemorySize();
    void *memory = malloc(capacity);
    Clay_Initialize(Clay_CreateArenaWithCapacityAndMemory(capacity, memory), (Clay_Dimensions){640,480}, (Clay_ErrorHandler){0});
    for (int test = 0; test < 24; test++) {
        float width = (float[]){64,120,320,640}[test % 4];
        float height = (float[]){80,240,480}[(test / 4) % 3];
        Clay_LayoutDirection direction = test < 12 ? CLAY_LEFT_TO_RIGHT : CLAY_TOP_TO_BOTTOM;
        Clay_SetLayoutDimensions((Clay_Dimensions){width,height});
        Clay_BeginLayout();
        CLAY({.id = CLAY_ID("root"), .layout = {
            .sizing = { CLAY_SIZING_FIXED(width), CLAY_SIZING_FIXED(height) },
            .padding = {4,6,8,10}, .childGap = 3, .layoutDirection = direction,
            .childAlignment = {CLAY_ALIGN_X_CENTER, CLAY_ALIGN_Y_CENTER}
        }}) {
            CLAY({.id = CLAY_ID("fixed"),.layout = {.sizing = {CLAY_SIZING_FIXED(20), CLAY_SIZING_FIXED(18)}}}) {}
            CLAY({.id = CLAY_ID("grow"),.layout = {.sizing = {CLAY_SIZING_GROW(12,80), CLAY_SIZING_GROW(8,100)}}}) {}
            CLAY({.id = CLAY_ID("percent"),.layout = {.sizing = {CLAY_SIZING_PERCENT(.25), CLAY_SIZING_PERCENT(.4)}}}) {}
            CLAY({.id = CLAY_ID("nested"),.layout = {.sizing = {CLAY_SIZING_FIT(0,200),CLAY_SIZING_FIT(0,200)}, .padding = {2,2,2,2}, .childGap = 2, .layoutDirection = direction}}) {
                CLAY({.id = CLAY_ID("leaf1"),.layout = {.sizing = {CLAY_SIZING_FIXED(14),CLAY_SIZING_FIXED(11)}}}) {}
                CLAY({.id = CLAY_ID("leaf2"),.layout = {.sizing = {CLAY_SIZING_FIXED(10),CLAY_SIZING_FIXED(9)}}}) {}
            }
        }
        Clay_EndLayout();
        Clay_ElementId ids[] = {CLAY_ID("root"), CLAY_ID("fixed"), CLAY_ID("grow"), CLAY_ID("percent"), CLAY_ID("nested"), CLAY_ID("leaf1"), CLAY_ID("leaf2")};
        for (int i = 0; i < 7; i++) {
            Clay_BoundingBox b = Clay_GetElementData(ids[i]).boundingBox;
            printf("%d %d %.4f %.4f %.4f %.4f\n",test,i,b.x,b.y,b.width,b.height);
        }
    }
    free(memory);
}
