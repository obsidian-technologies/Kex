/*
 * gen_theme.c - builds the "Kex Colorwave" VS Code theme.
 *
 *   gcc -O2 -o tools/gen_theme.exe tools/gen_theme.c
 *   tools/gen_theme.exe > vscode-extension/themes/kex-color-theme.json
 *
 * Keeping the palette in C means the theme can be regenerated without any
 * runtime or package, and the generator itself is tiny and dependency free.
 */
#include <stdio.h>
#include <string.h>

typedef struct {
    const char *scope;
    const char *fg;
    const char *style;
} Token;

typedef struct {
    const char *key;
    const char *value;
} Color;

static const Color COLORS[] = {
    {"editor.background", "#0e1116"},
    {"editor.foreground", "#e6edf3"},
    {"editorLineNumber.foreground", "#3b4552"},
    {"editorLineNumber.activeForeground", "#82aaff"},
    {"editorCursor.foreground", "#7bdff2"},
    {"editor.selectionBackground", "#274060"},
    {"editor.selectionHighlightBackground", "#1f3352"},
    {"editor.wordHighlightBackground", "#1f3352"},
    {"editor.findMatchBackground", "#5c4b1f"},
    {"editor.findMatchHighlightBackground", "#3d3320"},
    {"editor.lineHighlightBackground", "#131922"},
    {"editorIndentGuide.background1", "#1c2530"},
    {"editorIndentGuide.activeBackground1", "#334155"},
    {"editorWhitespace.foreground", "#1c2530"},
    {"editorBracketMatch.background", "#1f3352"},
    {"editorBracketMatch.border", "#82aaff"},
    {"editorGutter.background", "#0e1116"},
    {"sideBar.background", "#0b0e13"},
    {"sideBar.foreground", "#c8d3df"},
    {"sideBarTitle.foreground", "#e6edf3"},
    {"activityBar.background", "#0b0e13"},
    {"activityBar.foreground", "#82aaff"},
    {"activityBar.activeBorder", "#ff7ab2"},
    {"statusBar.background", "#0b0e13"},
    {"statusBar.foreground", "#c8d3df"},
    {"titleBar.activeBackground", "#0b0e13"},
    {"titleBar.activeForeground", "#e6edf3"},
    {"menu.background", "#0b0e13"},
    {"menu.foreground", "#c8d3df"},
    {"button.background", "#4f8cff"},
    {"button.foreground", "#0b0e13"},
    {"input.background", "#131922"},
    {"input.foreground", "#e6edf3"},
    {"input.border", "#273244"},
    {"dropdown.background", "#131922"},
    {"dropdown.border", "#273244"},
    {"list.activeSelectionBackground", "#1f3352"},
    {"list.activeSelectionForeground", "#e6edf3"},
    {"list.hoverBackground", "#161d27"},
    {"panel.background", "#0b0e13"},
    {"panel.border", "#1c2530"},
    {"terminal.background", "#0b0e13"},
    {"terminal.foreground", "#e6edf3"},
    {"editorGroupHeader.tabsBackground", "#0b0e13"},
    {"tab.activeBackground", "#0e1116"},
    {"tab.inactiveBackground", "#0b0e13"},
    {"tab.activeForeground", "#e6edf3"},
    {"tab.inactiveForeground", "#7d8590"},
    {"badge.background", "#ff7ab2"},
    {"badge.foreground", "#0b0e13"},
    {"focusBorder", "#4f8cff"},
    {"scrollbarSlider.background", "#273244"},
    {"scrollbarSlider.hoverBackground", "#334155"},
};

static const Token TOKENS[] = {
    {"comment", "#6b7280", "italic"},
    {"punctuation.definition.comment", "#6b7280", "italic"},
    {"keyword.control.conditional", "#ff7ab2", "bold"},
    {"keyword.control.loop", "#ff9e64", "bold"},
    {"keyword.control.flow", "#ff7ab2", "bold"},
    {"keyword.control.exception", "#ff7ab2", "italic"},
    {"keyword.control.import", "#c792ea", "italic"},
    {"storage.type", "#c792ea", "bold"},
    {"storage.type.function", "#c792ea", "bold italic"},
    {"keyword.other.system", "#f78c6c", ""},
    {"constant.language", "#ffd166", ""},
    {"constant.language.boolean", "#ffd166", ""},
    {"constant.language.null", "#ffd166", "italic"},
    {"support.type", "#ffb86c", ""},
    {"constant.numeric", "#79dafa", ""},
    {"support.function.builtin", "#4fd6be", ""},
    {"support.function.magicwand", "#ffcb6b", "bold"},
    {"support.function.kexco", "#c3e88d", ""},
    {"support.function.method", "#7bdff2", ""},
    {"entity.name.function", "#82aaff", "bold"},
    {"entity.name.function.call", "#82aaff", ""},
    {"variable.parameter", "#f2cc60", "italic"},
    {"variable.other", "#d7e2ef", ""},
    {"variable.other.readwrite", "#d7e2ef", ""},
    {"variable.other.property", "#b8c7ff", ""},
    {"keyword.operator", "#89ddff", ""},
    {"keyword.operator.assignment", "#ff9e64", "bold"},
    {"keyword.operator.comparison", "#89ddff", ""},
    {"keyword.operator.logical", "#c792ea", ""},
    {"keyword.operator.bitwise", "#89ddff", ""},
    {"keyword.operator.arithmetic", "#89ddff", ""},
    {"keyword.operator.arrow", "#ff7ab2", "bold"},
    {"keyword.operator.range", "#89ddff", ""},
    {"punctuation.definition.block", "#ffd166", ""},
    {"punctuation.definition.array", "#9aa5b1", ""},
    {"punctuation.section.group", "#9aa5b1", ""},
    {"punctuation.separator", "#9aa5b1", ""},
    {"punctuation.accessor", "#9aa5b1", ""},
    {"string", "#a5e075", ""},
    {"string.quoted.single", "#a5e075", ""},
    {"string.template", "#a5e075", ""},
    {"string.template.multiline", "#a5e075", ""},
    {"constant.character.escape", "#ffd580", "bold"},
    {"meta.interpolation", "#e6edf3", ""},
    {"constant.other.format-spec", "#ffb86c", ""},
    {"invalid", "#ff5370", "bold underline"},
};

static void print_colors(void)
{
    size_t count = sizeof(COLORS) / sizeof(COLORS[0]);
    size_t i;
    puts("  \"colors\": {");
    for (i = 0; i < count; i++) {
        printf("    \"%s\": \"%s\"%s\n",
               COLORS[i].key,
               COLORS[i].value,
               i + 1 < count ? "," : "");
    }
    puts("  },");
}

static void print_tokens(void)
{
    size_t count = sizeof(TOKENS) / sizeof(TOKENS[0]);
    size_t i;
    puts("  \"tokenColors\": [");
    for (i = 0; i < count; i++) {
        puts("    {");
        printf("      \"scope\": \"%s\",\n", TOKENS[i].scope);
        if (strlen(TOKENS[i].style) == 0) {
            printf("      \"settings\": { \"foreground\": \"%s\" }\n", TOKENS[i].fg);
        } else {
            printf("      \"settings\": { \"foreground\": \"%s\", \"fontStyle\": \"%s\" }\n",
                   TOKENS[i].fg,
                   TOKENS[i].style);
        }
        printf("    }%s\n", i + 1 < count ? "," : "");
    }
    puts("  ]");
}

int main(void)
{
    puts("{");
    puts("  \"$schema\": \"vscode://schemas/color-theme\",");
    puts("  \"name\": \"Kex Colorwave\",");
    puts("  \"type\": \"dark\",");
    print_colors();
    print_tokens();
    puts("}");
    return 0;
}
