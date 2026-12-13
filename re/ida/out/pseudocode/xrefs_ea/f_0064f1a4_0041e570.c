double __usercall sub_41E570@<st0>(int a1@<eax>, int a2@<edx>)
{
  float v3; // [esp+Ch] [ebp-10h]
  float v4; // [esp+14h] [ebp-8h]

  v4 = *(float *)(dword_64F1A4 + 84 * a2) - *(float *)(dword_64F1A4 + 84 * a1);
  v3 = *(float *)(dword_64F1A4 + 84 * a2 + 8) - *(float *)(dword_64F1A4 + 84 * a1 + 8);
  sub_547250(v4, v3);
  return v4;
}
