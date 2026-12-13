int __usercall sub_4408D0@<eax>(float *a1@<eax>, double a2@<st1>)
{
  int v2; // ecx
  double v3; // st7
  float v5[3]; // [esp+0h] [ebp-1Ch] BYREF
  float *v6; // [esp+Ch] [ebp-10h]
  float *v7; // [esp+10h] [ebp-Ch]
  int v8; // [esp+14h] [ebp-8h]
  _DWORD *v9; // [esp+18h] [ebp-4h]

  v7 = a1;
  v6 = a1;
  v9 = (_DWORD *)(*((_DWORD *)a1 + 1) + 248);
  if ( sub_511D90() != 0
    && (sub_43E2A0(*(_WORD *)(dword_64F1A4 + 84 * *((_DWORD *)v7 + 30) + 76)) != 0
     || sub_43E2A0(*(_WORD *)(dword_64F1A4 + 84 * *v9 + 76)) != 0) )
  {
    *((_DWORD *)v6 + 81) = *(_DWORD *)(*((_DWORD *)v7 + 1) + 1476) >= 7;
  }
  v8 = sub_43F860(v9, v5, *((_DWORD *)v6 + 81));
  v3 = v7[5];
  if ( v3 != v5[0] || (v3 = v7[6]) != v5[1] || (v3 = v7[7]) != v5[2] )
    sub_512880();
  sub_440840(v7, v5, v2, v6[86], v6[87]);
  *((_DWORD *)v7 + 50) = v8;
  sub_43BB50((int)v7, v7 + 5);
  return sub_43F790(v7, a2, v3);
}
