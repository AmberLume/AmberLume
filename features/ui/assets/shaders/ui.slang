struct UiVertex {
    float2 position;
    float2 texture_coordinates;
    float4 color;
};

enum UiDrawMode : uint {
    Solid = 0,
    Texture = 1,
};

struct UiDraw {
    uint image;
    UiDrawMode mode;
};
