int sub_460EE0()
{
  const char *v0; // eax
  const char *v2; // [esp-8h] [ebp-86h]
  _DWORD v3[63]; // [esp+0h] [ebp-7Eh] BYREF
  int v4; // [esp+FCh] [ebp+7Eh]

  v4 = 0;
  v0 = (const char *)sub_4FC9D0(a0000);
  sprintf_(v3, "%straffic\\choppers\\%s\\%s.viv", v0, v2, aCar_8);
  v4 = sub_548540(v3[0]);
  sub_4F7340();
  return v4;
}
