float *__usercall sub_41B250@<eax>(int a1@<eax>, float *a2@<esi>)
{
  float *v3; // esi
  float v5; // [esp+Ch] [ebp-1Ch]
  float v6; // [esp+10h] [ebp-18h]
  float v7; // [esp+14h] [ebp-14h]
  float v8; // [esp+18h] [ebp-10h]

  v3 = (float *)(84 * *(_DWORD *)(a1 + 248) + dword_64F1A4);
  v8 = *v3++;
  v7 = v3[1] - *(float *)(a1 + 16);
  v6 = *v3 - *(float *)(a1 + 12);
  v5 = v8 - *(float *)(a1 + 8);
  *a2 = v5;
  a2[1] = v6;
  a2[2] = v7;
  return a2;
}
