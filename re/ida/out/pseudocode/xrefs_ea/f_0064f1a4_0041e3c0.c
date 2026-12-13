double __usercall sub_41E3C0@<st0>(int a1@<eax>, int a2@<edx>, float *a3@<esi>)
{
  double result; // st7
  float v4; // [esp+0h] [ebp-4Ch]
  float v5; // [esp+4h] [ebp-48h]
  float v6; // [esp+8h] [ebp-44h]
  float v7; // [esp+18h] [ebp-34h]
  float v8; // [esp+1Ch] [ebp-30h]
  float v9; // [esp+20h] [ebp-2Ch]
  float v10; // [esp+3Ch] [ebp-10h]

  v10 = sub_41E0D0(a2, a1, 0.0);
  v9 = *(float *)(dword_64F1A4 + 84 * a1 + 44) * v10;
  v8 = *(float *)(dword_64F1A4 + 84 * a1 + 40) * v10;
  v7 = *(float *)(dword_64F1A4 + 84 * a1 + 36) * v10;
  v6 = *(float *)(dword_64F1A4 + 84 * a1 + 8) + v9;
  v5 = *(float *)(dword_64F1A4 + 84 * a1 + 4) + v8;
  v4 = *(float *)(dword_64F1A4 + 84 * a1) + v7;
  *a3 = v4;
  a3[1] = v5;
  a3[2] = v6;
  __asm { ffree   st }
  return result;
}
