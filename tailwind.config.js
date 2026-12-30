/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{vue,js,ts,jsx,tsx}"],
  theme: {
    extend: {
      colors: {
        brand: {
          50: "#fef2f4",
          100: "#fde6ea",
          200: "#fbd0d8",
          300: "#f7a8b8",
          400: "#f07591",
          500: "#e3466c",
          600: "#b3122e",
          700: "#7a0c1e",
          800: "#630a18",
          900: "#4c0713",
          950: "#2e030a",
        },
        sail: {
          primary: "#7A0C1E",
          bright: "#B3122E",
          gold: "#C9A227",
          softGold: "#E8C766",
          emerald: "#0E9B6B",
          cream: "#FFF6E0",
        },
      },
      fontFamily: {
        sans: [
          "Poppins",
          "Segoe UI",
          "system-ui",
          "-apple-system",
          "BlinkMacSystemFont",
          "Roboto",
          "sans-serif",
        ],
      },
    },
  },
  plugins: [],
};
