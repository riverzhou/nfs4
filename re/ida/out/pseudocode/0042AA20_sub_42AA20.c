int __usercall sub_42AA20@<eax>(int result@<eax>, int a2@<edx>)
{
  char *v2; // esi
  char *v3; // edi
  char v4; // al
  char v5; // al
  char *v6; // esi
  char *v7; // edi
  char v8; // al
  char v9; // al
  char *v10; // edi
  char *v11; // esi
  char v12; // al
  char v13; // al
  char *v14; // esi
  char *v15; // edi
  char v16; // al
  char v17; // al
  char *v18; // edi
  char *v19; // esi
  char v20; // al
  char v21; // al
  char *v22; // esi
  char *v23; // edi
  char v24; // al
  char v25; // al
  char *v26; // edi
  char *v27; // esi
  char v28; // al
  char v29; // al
  char *v30; // esi
  char *v31; // edi
  char v32; // al
  char v33; // al
  char v34[260]; // [esp+0h] [ebp-230h] BYREF
  char v35[260]; // [esp+104h] [ebp-12Ch] BYREF
  int v36; // [esp+208h] [ebp-28h]
  int v37; // [esp+20Ch] [ebp-24h]
  int v38; // [esp+210h] [ebp-20h] BYREF
  int v39; // [esp+218h] [ebp-18h]
  int v40; // [esp+21Ch] [ebp-14h]
  int v41; // [esp+220h] [ebp-10h]
  int v42; // [esp+224h] [ebp-Ch]
  char *v43; // [esp+228h] [ebp-8h]
  int v44; // [esp+22Ch] [ebp-4h]

  v43 = (char *)result;
  v44 = a2;
  if ( dword_5AEBF4 != 0 )
  {
    v2 = v43;
    v3 = v35;
    do
    {
      v4 = *v2;
      *v3 = *v2;
      if ( v4 == 0 )
        break;
      v5 = v2[1];
      v2 += 2;
      v3[1] = v5;
      v3 += 2;
    }
    while ( v5 != 0 );
    v6 = aViv;
    v7 = &v35[strlen(v35)];
    do
    {
      v8 = *v6;
      *v7 = *v6;
      if ( v8 == 0 )
        break;
      v9 = v6[1];
      v6 += 2;
      v7[1] = v9;
      v7 += 2;
    }
    while ( v9 != 0 );
    v36 = sub_510620();
    if ( dword_7C4BEC != 1 || v44 == 1 )
    {
      if ( v44 != 0 )
      {
        sub_510890(&v38, aOcarengBnk);
        if ( v38 != 0 )
          goto LABEL_29;
        v26 = v34;
        v27 = (char *)sub_4FC9D0(*(_DWORD *)v34);
        do
        {
          v28 = *v27;
          *v26 = *v27;
          if ( v28 == 0 )
            break;
          v29 = v27[1];
          v27 += 2;
          v26[1] = v29;
          v26 += 2;
        }
        while ( v29 != 0 );
        v30 = aGenocar;
        v31 = &v34[strlen(v34)];
        do
        {
          v32 = *v30;
          *v31 = *v30;
          if ( v32 == 0 )
            break;
          v33 = v30[1];
          v30 += 2;
          v31[1] = v33;
          v31 += 2;
        }
        while ( v33 != 0 );
      }
      else
      {
        sub_510890(&v38, aCarengBnk);
        if ( v38 != 0 )
        {
LABEL_29:
          v39 = sub_545990();
          fseek_();
          fread_(v37, v38);
          sub_510850();
          v42 = sub_548230();
          if ( v42 == 7 )
          {
            sub_548280();
            v40 = sub_545990();
            sub_5482B0();
            sub_545B30();
            v39 = v40;
          }
          dword_5CF098[3 * v44] = v41;
          result = v39;
          dword_5CF0A0[3 * v44] = v39;
          return result;
        }
        v18 = v34;
        v19 = (char *)sub_4FC9D0(*(_DWORD *)v34);
        do
        {
          v20 = *v19;
          *v18 = *v19;
          if ( v20 == 0 )
            break;
          v21 = v19[1];
          v19 += 2;
          v18[1] = v21;
          v18 += 2;
        }
        while ( v21 != 0 );
        v22 = aEngine;
        v23 = &v34[strlen(v34)];
        do
        {
          v24 = *v22;
          *v23 = *v22;
          if ( v24 == 0 )
            break;
          v25 = v22[1];
          v22 += 2;
          v23[1] = v25;
          v23 += 2;
        }
        while ( v25 != 0 );
      }
    }
    else
    {
      sub_510890(&v38, aScarengBnk);
      if ( v38 != 0 )
        goto LABEL_29;
      v10 = v34;
      v11 = (char *)sub_4FC9D0(*(_DWORD *)v34);
      do
      {
        v12 = *v11;
        *v10 = *v11;
        if ( v12 == 0 )
          break;
        v13 = v11[1];
        v11 += 2;
        v10[1] = v13;
        v10 += 2;
      }
      while ( v13 != 0 );
      v14 = aSengine;
      v15 = &v34[strlen(v34)];
      do
      {
        v16 = *v14;
        *v15 = *v14;
        if ( v16 == 0 )
          break;
        v17 = v14[1];
        v14 += 2;
        v15[1] = v17;
        v15 += 2;
      }
      while ( v17 != 0 );
    }
    sub_4206F0();
    return sub_510850();
  }
  return result;
}
