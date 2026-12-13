_DWORD *__usercall sub_4395F0@<eax>(int a1@<eax>, float *a2@<edx>, _DWORD *a3@<esi>)
{
  _DWORD *v3; // ecx
  int v4; // edx
  int v5; // eax
  int v7; // [esp+0h] [ebp-44h]
  int v8; // [esp+4h] [ebp-40h]
  int v9; // [esp+8h] [ebp-3Ch]
  _DWORD v10[3]; // [esp+Ch] [ebp-38h] BYREF
  int v11; // [esp+18h] [ebp-2Ch]
  int v12; // [esp+1Ch] [ebp-28h]
  int v13; // [esp+20h] [ebp-24h]
  int v14; // [esp+28h] [ebp-1Ch]
  int v15; // [esp+2Ch] [ebp-18h]
  int v16; // [esp+30h] [ebp-14h]
  int v17; // [esp+34h] [ebp-10h]
  int v18; // [esp+38h] [ebp-Ch]
  int v19; // [esp+3Ch] [ebp-8h]
  float *v20; // [esp+40h] [ebp-4h]

  v3 = a3;
  v19 = a1;
  v20 = a2;
  if ( *(_DWORD *)(a1 + 64) == 0 || *(_DWORD *)(v19 + 76) != 0 )
  {
    v4 = dword_64F1A4;
    *v20 = *(float *)(dword_64F1A4 + 84 * *(_DWORD *)v19 + 36);
    v20[1] = *(float *)(v4 + 84 * *(_DWORD *)v19 + 40);
    v20[2] = *(float *)(v4 + 84 * *(_DWORD *)v19 + 44);
    v20[3] = *(float *)(v4 + 84 * *(_DWORD *)v19 + 12);
    v20[4] = *(float *)(v4 + 84 * *(_DWORD *)v19 + 16);
    v20[5] = *(float *)(v4 + 84 * *(_DWORD *)v19 + 20);
    v20[6] = *(float *)(v4 + 84 * *(_DWORD *)v19 + 24);
    v20[7] = *(float *)(v4 + 84 * *(_DWORD *)v19 + 28);
    v20[8] = *(float *)(v4 + 84 * *(_DWORD *)v19 + 32);
    v5 = 84 * *(_DWORD *)v19;
    v11 = *(_DWORD *)(v4 + v5);
    v12 = *(_DWORD *)(v4 + v5 + 4);
    v13 = *(_DWORD *)(v4 + v5 + 8);
  }
  else
  {
    v20[3] = *(float *)(v19 + 36);
    v16 = *((_DWORD *)v20 + 3);
    v20[4] = *(float *)(v19 + 40);
    v17 = *((_DWORD *)v20 + 4);
    v20[5] = *(float *)(v19 + 44);
    v18 = *((_DWORD *)v20 + 5);
    v20[6] = *(float *)(v19 + 48);
    *(float *)v10 = v20[6];
    v20[7] = *(float *)(v19 + 52);
    *(float *)&v10[1] = v20[7];
    v20[8] = *(float *)(v19 + 56);
    *(float *)&v10[2] = v20[8];
    sub_547030(a3, v10);
    *(_DWORD *)v20 = v7;
    *((_DWORD *)v20 + 1) = v8;
    *((_DWORD *)v20 + 2) = v9;
    v11 = **(_DWORD **)(v19 + 20);
    v12 = *(_DWORD *)(*(_DWORD *)(v19 + 20) + 4);
    v13 = *(_DWORD *)(*(_DWORD *)(v19 + 20) + 8);
  }
  v14 = v12;
  v15 = v13;
  *v3 = v11;
  v3[1] = v14;
  v3[2] = v15;
  return v3;
}
