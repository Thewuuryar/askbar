export default [
  {
    files: ["services/admin/src/ui/**/*.js", "clients/desktop/ui/**/*.js"],
    linterOptions: {
      noInlineConfig: true,
    },
    rules: {
      "no-restricted-syntax": [
        "error",
        {
          selector:
            'AssignmentExpression[operator="="] > MemberExpression:matches([property.name="style"], [object.property.name="style"])',
          message:
            "Inline style: do not assign to element.style in script; use a token or a class.",
        },
        {
          selector: 'BinaryExpression[operator="+"][right.value=/px/]',
          message:
            "Hard-coded px: concatenating a value with a literal px string; use a token or rem value.",
        },
        {
          selector: 'Literal[value=/style=/]',
          message:
            'Inline style attribute: do not build a style= attribute in a string.',
        },
      ],
    },
  },
];
