in vec3 vertexPosition;
in vec3 vertexNormal;
in vec3 vertexColor;
uniform vec4 payload[7];
out vec3 paint;
void main() {
    mat4 projection = mat4(payload[0], payload[1], payload[2], payload[3]);
    gl_Position = projection * vec4(vertexPosition, 1.0);
    vec3 normal = vertexNormal;
    float light = dot(normal, payload[4].xyz);
    float band = smoothstep(-0.1, 0.09, light);
    vec3 shade = mix(vec3(0.53,0.62,0.76), vec3(1.06,1.0,0.93), band);
    float shine = max(light, 0.0);
    shade += 0.21 * shine * shine;
    vec3 tint = vertexColor * shade + vec3(0.013,0.014,0.027);
    float neon = smoothstep(0.75,1.0,max(min(vertexColor.g,vertexColor.b),min(vertexColor.r,vertexColor.g)));
    tint = mix(tint,vertexColor*1.15,neon);
    if (payload[5].w > 0.5) tint = vertexColor;
    float depth = smoothstep(10.0,64.0,gl_Position.w) * payload[4].w;
    paint = mix(tint, payload[5].rgb, depth);
    paint = mix(paint, vec3(1.0,0.91,0.62),payload[6].x);
    if (payload[6].y > 0.5) gl_Position.z = gl_Position.z * 0.11 - 0.88 * gl_Position.w;
}
