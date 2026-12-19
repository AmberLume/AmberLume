struct UiVertex {
    float2 position;
    float2 texture_coordinates;
    float4 color;
};

enum UiDrawMode : uint {
    Color = 0,
    Image = 1,
    Text = 2,
};

struct UiDraw {
    uint image;
    UiDrawMode mode;
};
