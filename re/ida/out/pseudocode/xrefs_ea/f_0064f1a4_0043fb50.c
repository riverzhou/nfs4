int __usercall sub_43FB50@<eax>(float *a1@<eax>, double a2@<st1>)
{
  int v2; // ecx
  double v3; // st7
  int v4; // ecx
  float v6[3]; // [esp+0h] [ebp-1Ch] BYREF
  float *v7; // [esp+Ch] [ebp-10h]
  float *v8; // [esp+10h] [ebp-Ch]
  int v9; // [esp+14h] [ebp-8h]
  _DWORD *v10; // [esp+18h] [ebp-4h]

  v8 = a1;
  v7 = a1;
  v10 = (_DWORD *)(*((_DWORD *)a1 + 1) + 248);
  if ( sub_511D90() != 0
    && *(_BYTE *)(*((_DWORD *)v8 + 1) + 6) != 0
    && (sub_43E2A0(*(_WORD *)(dword_64F1A4 + 84 * *((_DWORD *)v8 + 30) + 76)) != 0
     || sub_43E2A0(*(_WORD *)(dword_64F1A4 + 84 * *v10 + 76)) != 0) )
  {
    *((_DWORD *)v7 + 81) = *(_DWORD *)(*((_DWORD *)v8 + 1) + 1476) < 7;
  }
  v9 = sub_43F860(v10, v6, *((_DWORD *)v7 + 81));
  v3 = v8[5];
  if ( v3 != v6[0] || (v3 = v8[6]) != v6[1] || (v3 = v8[7]) != v6[2] )
  {
    v4 = dword_661960 + 1;
    v7[78] = 0.0;
    dword_661960 = v4;
    if ( v4 < 3 )
    {
      *((_DWORD *)v7 + 80) = 1;
    }
    else
    {
      v7[80] = 0.0;
      v8[21] = 0.0;
      dword_661960 = 0;
    }
    sub_512880();
  }
  sub_43ECA0((int)v8, v6, v2, v7[73]);
  *((_DWORD *)v8 + 50) = v9;
  sub_43BB50((int)v8, v8 + 5);
  return sub_43F790(v8, a2, v3);
}
